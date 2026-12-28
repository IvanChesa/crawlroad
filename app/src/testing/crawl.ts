import { CrawlData, PageData } from '../app/core/api-types';

export const page = (path: string, rest: Partial<PageData> = {}): PageData => ({
  u: `https://a.example${path}`,
  s: 200,
  ct: 'text/html',
  d: 1,
  h: {},
  ...rest,
});

/** The data of a small crawl, for the tests. */
export function crawlData(changes: Partial<CrawlData> = {}): CrawlData {
  return {
    v: 1,
    tool: 'Crawlroad',
    version: '0.1.0',
    seed: 'https://a.example/',
    started: '2026-12-27T20:35:05+01:00',
    duration: 1,
    command: 'crawlroad https://a.example/',
    config: null,
    settings: { mode: 'site' } as CrawlData['settings'],
    truncated: false,
    interrupted: false,
    robots: null,
    sitemaps: [],
    sitemap_urls: 0,
    summary: {} as CrawlData['summary'],
    limits: { title: [30, 60], description: [70, 160], slow_ms: 1000, deep_clicks: 3 },
    rules: [
      ['broken-page', 'error', 'Broken page', '', '', ''],
      ['no-title', 'warning', 'No title', '', '', ''],
      ['quiet', 'notice', 'Quiet', '', '', ''],
    ],
    not_run: [],
    issues: [],
    pages: [page('/', { d: 0 })],
    ...changes,
  };
}
