import { CrawlData } from '../core/api-types';
import { crawlData } from '../../testing/crawl';
import { sitemapOf } from './sitemap';

const why = (pages: number, changes: Partial<CrawlData> = {}) =>
  sitemapOf(crawlData({ summary: { indexable_pages: pages } as CrawlData['summary'], ...changes }))
    .why;

describe('a sitemap from a kept crawl', () => {
  it('comes from a whole site', () => {
    expect(why(1)).toBe('');
    expect(why(0)).toBe('empty');
    expect(why(50_000)).toBe('');
    expect(why(50_001)).toBe('large');
  });

  it('does not come from a part of it', () => {
    const settings = crawlData().settings;
    expect(why(9, { truncated: true })).toBe('cut');
    expect(why(9, { interrupted: true })).toBe('cut');
    expect(why(9, { settings: { ...settings, max_depth: 2 } })).toBe('cut');
    expect(why(9, { settings: { ...settings, mode: 'list' } })).toBe('named');
  });
});
