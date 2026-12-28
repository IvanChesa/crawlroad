import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { AnswerClass, Crawl, Page, addAnswer, dropAnswers, liveCrawl } from '../model/crawl';
import { Words } from '../words/words';
import { Api, ApiError } from './api';
import { CrawlRequest, JobTold, Outcome, Progress, StreamMessage } from './api-types';

const NOTHING: Progress = {
  phase: 'start',
  stopping: false,
  done: 0,
  queued: 0,
  broken: 0,
  redirects: 0,
  blocked: 0,
  seconds: 0,
};

/** Without a word for this long, the program is not there. It says something every five seconds. */
export const SILENCE_MS = 10_000;
const RETRY_MS = 3_000;
/** How long a crawl that was started is waited for in the stream. */
const TOLD_MS = 5_000;
const LAST = 9;

/** What the program is doing, as it says it. It is the only one that reads the stream. */
@Injectable({ providedIn: 'root' })
export class Live {
  private readonly api = inject(Api);
  private readonly words = inject(Words);

  /** `lost`: nobody answers. `closed`: it said that it was closing. */
  readonly line = signal<'opening' | 'open' | 'lost' | 'closed'>('opening');
  /** The crawl that runs or, if there is none, the last one since the program was opened. */
  readonly job = signal<JobTold | null>(null);
  readonly progress = signal<Progress>(NOTHING);
  readonly outcome = signal<Outcome | null>(null);
  /** It changes when the list of crawls has to be asked for again. */
  readonly crawlsVersion = signal(0);
  /** The answers. It is one object that grows: `count` says that it has. */
  crawl: Crawl = liveCrawl('', 'site');
  readonly count = signal(0);
  readonly last = signal<Page[]>([]);

  /** Another crawl, that starts when this one ends if the page is still open. */
  readonly waiting = signal<CrawlRequest | null>(null);
  /** The program was closed with a crawl running, and nobody said what to do with it. */
  readonly hasLostCrawl = signal(false);

  readonly isRunning = computed(() => !!this.job() && !this.outcome());
  /** It did not start, or it broke. */
  readonly isShut = computed(() => ['shut', 'failed'].includes(this.outcome()?.kind ?? ''));
  /** Nothing of it will be kept. One that ends well does not say it while it is being opened. */
  readonly isNotKept = computed(() => this.hasLostCrawl() || this.isShut());
  readonly isGone = computed(() => this.line() === 'lost' || this.line() === 'closed');
  /** What the crawl is known to have, at least. */
  readonly known = computed(() => this.progress().done + this.progress().queued);

  private stream: AbortController | null = null;
  private expected: { id: string; done: () => void } | null = null;
  private retry: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    // A page that nobody sees gives its connection to the others: a browser only has six.
    document.addEventListener('visibilitychange', () => {
      if (document.hidden) this.leave();
      else if (this.api.door() === 'in' && this.line() !== 'closed') void this.follow();
    });
    effect(() => {
      const isIn = this.api.door() === 'in';
      // Another tab came in with a new key: the program is open again.
      this.api.newKeys();
      untracked(() => {
        if (isIn && !document.hidden) void this.follow();
        else this.leave();
      });
    });
  }

  /** Start a crawl. If there is one running, this one waits for it. */
  async start(request: CrawlRequest): Promise<'started' | 'waiting'> {
    try {
      const { job } = await this.api.post<{ job: string }>('/api/job', request);
      await this.untilTold(job);
      return 'started';
    } catch (error) {
      if (!(error instanceof ApiError) || error.code !== 'crawling') throw error;
      this.waiting.set(request);
      return 'waiting';
    }
  }

  /**
   * The answer to starting a crawl can come before the stream names it. Until
   * then there is no crawl to watch, or it is still the one before.
   */
  private untilTold(id: string): Promise<void> {
    if (this.job()?.id === id) return Promise.resolve();
    return new Promise((done) => {
      this.expected = { id, done };
      setTimeout(done, TOLD_MS);
    });
  }

  async stop(keep: boolean): Promise<void> {
    const job = this.job();
    if (job) await this.api.post('/api/job/stop', { job: job.id, keep });
  }

  /** Close the program. With a crawl running it has to be said what happens to it. */
  async quit(crawl?: 'keep' | 'throw_away'): Promise<void> {
    await this.api.post('/api/quit', crawl ? { crawl } : {});
  }

  /** Try now, without waiting for the next time. */
  reconnect(): Promise<void> {
    this.line.set('opening');
    return this.follow();
  }

  private leave(): void {
    clearTimeout(this.retry);
    this.stream?.abort();
    this.stream = null;
  }

  private async follow(): Promise<void> {
    this.leave();
    const stream = new AbortController();
    this.stream = stream;
    const isMine = () => this.stream === stream;
    let last: StreamMessage['type'] | null;
    do {
      last = null;
      try {
        last = await this.read(stream);
      } catch (error) {
        // Without a key this page is out, and it is said elsewhere.
        if (error instanceof ApiError && this.api.door() === 'out') return;
      }
    } while (last === 'again' && isMine());
    if (!isMine()) return;

    if (this.isRunning() && last !== 'closing') this.hasLostCrawl.set(true);
    if (last === 'closing') return this.line.set('closed');
    this.line.set('lost');
    // If it is opened again, this page notices.
    this.retry = setTimeout(() => void this.follow(), RETRY_MS);
  }

  /** Reads until it ends, and says which message was the last one. */
  private async read(stream: AbortController): Promise<StreamMessage['type'] | null> {
    const job = this.job();
    const path = job ? `/api/stream?job=${job.id}&from=${this.crawl.pages.length}` : '/api/stream';
    const silence = new AbortController();
    let timer = setTimeout(() => silence.abort(), SILENCE_MS);
    const either = AbortSignal.any([stream.signal, silence.signal]);
    try {
      const answer = await this.api.open('GET', path, undefined, either);
      if (!answer.body) return null;
      const reader = answer.body.pipeThrough(new TextDecoderStream()).getReader();
      let left = '';
      let last: StreamMessage['type'] | null = null;
      for (;;) {
        const { done, value } = await reader.read();
        if (done) return last;
        clearTimeout(timer);
        timer = setTimeout(() => silence.abort(), SILENCE_MS);
        const lines = (left + value).split('\n');
        left = lines.pop() ?? '';
        for (const line of lines) {
          if (!line) continue;
          const message = JSON.parse(line) as StreamMessage;
          this.take(message);
          last = message.type;
        }
      }
    } finally {
      clearTimeout(timer);
    }
  }

  /** One message. See the table of docs/API.md. */
  take(message: StreamMessage): void {
    this.line.set('open');
    switch (message.type) {
      case 'now':
        this.takeNow(message.job);
        this.crawlsVersion.update((n) => n + 1);
        break;
      case 'progress':
        this.progress.set(message);
        break;
      case 'urls': {
        dropAnswers(this.crawl, message.from);
        const lang = this.words.lang();
        const pages = message.rows.map((row) => addAnswer(this.crawl, row, row.e?.[lang]));
        this.last.update((last) => [...pages.slice(-LAST).reverse(), ...last].slice(0, LAST));
        this.count.set(this.crawl.pages.length);
        break;
      }
      case 'ended':
        // It is said again each time that the stream is opened.
        if (this.outcome()) break;
        this.outcome.set(message.outcome);
        this.startWaiting();
        break;
      case 'crawls':
        this.crawlsVersion.update((n) => n + 1);
        break;
      case 'closing':
        this.line.set('closed');
    }
  }

  private takeNow(job: JobTold | null): void {
    const before = this.job();
    if (job && job.id === before?.id) {
      dropAnswers(this.crawl, job.from);
    } else {
      this.crawl = liveCrawl(job?.address ?? '', job?.settings.mode);
      this.progress.set(NOTHING);
      this.last.set([]);
      this.outcome.set(null);
    }
    if (job) this.hasLostCrawl.set(false);
    this.job.set(job);
    if (job && job.id === this.expected?.id) this.expected.done();
    this.count.set(this.crawl.pages.length);
  }

  private startWaiting(): void {
    const next = this.waiting();
    if (!next) return;
    this.waiting.set(null);
    // If somebody else was quicker, it goes on waiting.
    this.start(next).catch(() => undefined);
  }
}

/** How many answers there are of each kind, for the boxes of the strip. */
export const liveCounts = (progress: Progress): Record<Exclude<AnswerClass, 'ok'>, number> => ({
  broken: progress.broken,
  redirect: progress.redirects,
  blocked: progress.blocked,
});
