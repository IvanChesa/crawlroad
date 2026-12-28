import { TestBed } from '@angular/core/testing';
import { Api, ApiError, NoProgram } from './api';

const TICKET = 'abcdefghijklmnopqrstuvwx';
interface Asked {
  path: string;
  key: string | null;
  body: unknown;
}

/** A program that only knows some keys. */
function program(keys: string[], tickets: string[] = []) {
  const asked: Asked[] = [];
  const no = (code: string) =>
    Response.json({ error: { code, message: { en: code, es: code } } }, { status: 401 });
  vi.stubGlobal('fetch', (path: string, init: RequestInit) => {
    const key = new Headers(init.headers).get('Authorization')?.replace('Bearer ', '') ?? null;
    const body = init.body ? JSON.parse(init.body as string) : undefined;
    asked.push({ path, key, body });
    if (path === '/api/enter') {
      const isGood = tickets.includes(body.ticket);
      return Promise.resolve(isGood ? Response.json({ key: keys[0] }) : no('ticket_used'));
    }
    return Promise.resolve(key && keys.includes(key) ? Response.json({}) : no('no_key'));
  });
  return asked;
}

describe('coming in', () => {
  beforeEach(() => {
    localStorage.clear();
    history.replaceState(null, '', '/');
  });
  afterEach(() => vi.unstubAllGlobals());

  it('changes the ticket for a key, and takes it out of the address', async () => {
    program(['key'], [TICKET]);
    history.replaceState(null, '', `/crawl/x#${TICKET}`);
    const api = TestBed.inject(Api);
    await api.enter();
    expect(api.door()).toBe('in');
    expect(location.pathname + location.hash).toBe('/crawl/x');
    expect(localStorage.getItem('crawlroad-key')).toBe('key');
  });

  it('uses the key that was kept when the ticket is no longer good', async () => {
    program(['key']);
    localStorage.setItem('crawlroad-key', 'key');
    history.replaceState(null, '', `/#${TICKET}`);
    const api = TestBed.inject(Api);
    await api.enter();
    expect(api.door()).toBe('in');
  });

  it('says why it cannot come in, and does not keep a key that is not good', async () => {
    program(['key']);
    localStorage.setItem('crawlroad-key', 'old');
    const api = TestBed.inject(Api);
    await api.enter();
    expect(api.door()).toBe('out');
    expect(api.whyOut()?.en).toBe('no_key');
    expect(localStorage.getItem('crawlroad-key')).toBeNull();
  });

  it('takes the key with which another tab came in', async () => {
    const asked = program(['new']);
    localStorage.setItem('crawlroad-key', 'old');
    const api = TestBed.inject(Api);
    localStorage.setItem('crawlroad-key', 'new');
    await api.get('/api/about');
    expect(asked.map(({ key }) => key)).toEqual(['old', 'new']);
  });

  it('tells a program that says no from one that is closed', async () => {
    program([]);
    const api = TestBed.inject(Api);
    await expect(api.get('/api/about')).rejects.toBeInstanceOf(ApiError);
    vi.stubGlobal('fetch', () => Promise.reject(new TypeError('Failed to fetch')));
    await expect(api.get('/api/about')).rejects.toBeInstanceOf(NoProgram);
    vi.stubGlobal('fetch', () => Promise.resolve(new Response('Bad gateway', { status: 502 })));
    await expect(api.get('/api/about')).rejects.toBeInstanceOf(NoProgram);
  });
});
