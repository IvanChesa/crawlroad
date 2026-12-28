import { TestBed } from '@angular/core/testing';
import { Api } from './api';
import { CrawlRequest, JobTold, LiveRow, Settings } from './api-types';
import { Live } from './live';

const job = (id: string, from = 0): JobTold => ({
  id,
  from,
  started: '2026-12-27T20:35:05+01:00',
  address: 'https://a.example/',
  site: 'a.example',
  command: '',
  config: null,
  settings: { mode: 'site' } as Settings,
});
const rows = (...paths: string[]): LiveRow[] =>
  paths.map((path) => ({ u: `https://a.example${path}`, s: 200, d: 1 }));

describe('what the program says while it crawls', () => {
  let live: Live;
  const paths = () => live.crawl.pages.map((p) => p.path);

  beforeEach(() => {
    live = TestBed.inject(Live);
    live.take({ type: 'now', crawls: 0, job: job('one') });
    live.take({ type: 'urls', from: 0, rows: rows('/', '/a', '/b') });
  });

  it('adds the answers, the last ones first in their list', () => {
    expect(paths()).toEqual(['/', '/a', '/b']);
    expect(live.count()).toBe(3);
    expect(live.last().map((p) => p.path)).toEqual(['/b', '/a', '/']);
    expect(live.isRunning()).toBe(true);
  });

  it('does not count twice what comes again after a cut', () => {
    live.take({ type: 'now', crawls: 0, job: job('one', 2) });
    live.take({ type: 'urls', from: 2, rows: rows('/b', '/c') });
    expect(paths()).toEqual(['/', '/a', '/b', '/c']);
  });

  it('forgets the answers of another crawl', () => {
    live.take({ type: 'now', crawls: 1, job: job('two') });
    expect(paths()).toEqual([]);
    expect(live.count()).toBe(0);
    expect(live.last()).toEqual([]);
  });

  it('knows how it ended, also after a cut', () => {
    live.take({ type: 'ended', outcome: { kind: 'kept', crawl: 'k' } });
    expect(live.isRunning()).toBe(false);
    live.take({ type: 'now', crawls: 1, job: job('one', 3) });
    expect(live.outcome()).toEqual({ kind: 'kept', crawl: 'k' });
    live.take({ type: 'now', crawls: 1, job: job('two') });
    expect(live.outcome()).toBeNull();
  });

  it('is not kept if it was lost or did not start, and one that is being opened is', () => {
    expect(live.isNotKept()).toBe(false);
    live.hasLostCrawl.set(true);
    expect(live.isNotKept()).toBe(true);
    live.take({ type: 'now', crawls: 0, job: job('two') });
    live.take({ type: 'ended', outcome: { kind: 'kept', crawl: 'k' } });
    expect(live.isNotKept()).toBe(false);
    live.take({ type: 'now', crawls: 0, job: job('three') });
    live.take({
      type: 'ended',
      outcome: { kind: 'failed', error: { code: 'x', message: { en: '', es: '' } } },
    });
    expect(live.isNotKept()).toBe(true);
  });

  it('has started a crawl when the stream names it, and not before', async () => {
    vi.spyOn(TestBed.inject(Api), 'post').mockResolvedValue({ job: 'two' });
    let answer = '';
    void live.start({} as CrawlRequest).then((said) => (answer = said));
    await new Promise((done) => setTimeout(done));
    expect(answer).toBe('');
    live.take({ type: 'now', crawls: 0, job: job('two') });
    await new Promise((done) => setTimeout(done));
    expect(answer).toBe('started');
  });

  it('asks for the list of crawls when it changes', () => {
    const before = live.crawlsVersion();
    live.take({ type: 'crawls', crawls: 2 });
    expect(live.crawlsVersion()).toBe(before + 1);
  });

  it('says that the program is closing', () => {
    live.take({ type: 'closing' });
    expect(live.isGone()).toBe(true);
  });
});
