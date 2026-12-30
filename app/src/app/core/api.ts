import { Injectable, signal } from '@angular/core';
import { About, Both, Refusal } from './api-types';
import { store } from './store';

/** The program said no, and why. */
export class ApiError extends Error {
  readonly code: string;
  readonly refusal: Refusal;

  constructor(refusal: Refusal) {
    super(refusal.message.en);
    this.code = refusal.code;
    this.refusal = refusal;
  }
}

/** Nobody answered: the program is closed. */
export class NoProgram extends Error {}

/** Where the key is kept, for this page to be reloaded or opened in another tab. */
const KEY = 'key';
const TICKET = /^#[\w-]{20,}$/;

/** Everything that is asked of the program goes through here, with the key. */
@Injectable({ providedIn: 'root' })
export class Api {
  /** `out`: this page is not connected, and `whyOut` says why. */
  readonly door = signal<'entering' | 'in' | 'out'>('entering');
  readonly whyOut = signal<Both | null>(null);
  readonly about = signal<About | null>(null);
  /** How many times another tab has come in with another key. */
  readonly newKeys = signal(0);

  private key = store.get(KEY);

  constructor() {
    // Another tab came in, with the key of the program that is open now.
    addEventListener('storage', (event) => {
      if (event.key !== `crawlroad-${KEY}` || !event.newValue) return;
      this.key = event.newValue;
      if (this.door() === 'out') void this.connect();
      else this.newKeys.update((n) => n + 1);
    });
    // The address that the program gives, written in a tab where the application already is: only what
    // goes after the `#` changes, and then the browser does not load the page.
    addEventListener('hashchange', () => {
      if (TICKET.test(location.hash)) location.reload();
    });
  }

  /** The first thing that the page does: change the ticket of its address for a key. */
  async enter(): Promise<void> {
    const ticket = TICKET.test(location.hash) ? location.hash.slice(1) : '';
    // It is not left in the history.
    if (location.hash) history.replaceState(history.state, '', location.pathname + location.search);
    let refused: Both | null = null;
    if (ticket) {
      try {
        const { key } = await this.send<{ key: string }>('POST', '/api/enter', { ticket });
        this.key = key;
        store.set(KEY, key);
      } catch (error) {
        if (error instanceof ApiError) refused = error.refusal.message;
      }
    }
    await this.connect(refused);
  }

  /** Try with the key that there is. `refused` is what was said of the ticket. */
  async connect(refused: Both | null = null): Promise<void> {
    try {
      this.about.set(await this.get<About>('/api/about'));
      this.door.set('in');
    } catch (error) {
      if (refused) this.whyOut.set(refused);
      else if (error instanceof ApiError) this.whyOut.set(error.refusal.message);
      else this.whyOut.set(null);
      this.door.set('out');
    }
  }

  get<T>(path: string): Promise<T> {
    return this.send<T>('GET', path);
  }

  post<T>(path: string, body: unknown = {}): Promise<T> {
    return this.send<T>('POST', path, body);
  }

  patch<T>(path: string, body: unknown): Promise<T> {
    return this.send<T>('PATCH', path, body);
  }

  delete(path: string): Promise<unknown> {
    return this.send('DELETE', path);
  }

  upload<T>(path: string, file: Blob): Promise<T> {
    return this.send<T>('POST', path, file);
  }

  /** The answer as it comes, for the stream. */
  async open(
    method: string,
    path: string,
    body?: unknown,
    signal?: AbortSignal,
  ): Promise<Response> {
    const used = this.key;
    const headers: Record<string, string> = {};
    if (used) headers['Authorization'] = `Bearer ${used}`;
    if (body !== undefined) {
      headers['Content-Type'] =
        body instanceof Blob ? 'application/octet-stream' : 'application/json';
    }
    let answer: Response;
    try {
      answer = await fetch(path, {
        method,
        headers,
        body: body === undefined || body instanceof Blob ? body : JSON.stringify(body),
        signal,
      });
    } catch (error) {
      if (signal?.aborted) throw error;
      throw new NoProgram();
    }
    if (answer.ok) return answer;

    const refusal = await refusalOf(answer);
    if (!refusal) throw new NoProgram();
    if (refusal.code === 'no_key') {
      // Another page may have come in since, and then its key is the good one.
      const kept = store.get(KEY);
      if (kept && kept !== used) {
        this.key = kept;
        return this.open(method, path, body, signal);
      }
      store.remove(KEY);
      this.key = null;
      this.whyOut.set(refusal.message);
      this.door.set('out');
    }
    throw new ApiError(refusal);
  }

  private async send<T>(method: string, path: string, body?: unknown): Promise<T> {
    const answer = await this.open(method, path, body);
    try {
      return (await answer.json()) as T;
    } catch {
      // It was cut in the middle.
      throw new NoProgram();
    }
  }
}

/** Nothing if it is not the program who answers: another one took its port, or it is behind one. */
async function refusalOf(answer: Response): Promise<Refusal | null> {
  try {
    const { error } = (await answer.json()) as { error: Refusal };
    if (error.message.en) return error;
  } catch {
    // It is not what the program says.
  }
  return null;
}
