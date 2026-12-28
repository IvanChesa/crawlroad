import { CrawlData } from '../core/api-types';

/** What the protocol of the sitemaps lets a file have. */
const MOST = 50_000;

/**
 * Whether a crawl can give a sitemap, with the rules of the program, that has the last word. In one
 * that did not see the whole site pages would be missing.
 */
export function sitemapOf(data: CrawlData): {
  why: '' | 'cut' | 'named' | 'empty' | 'large';
  pages: number;
} {
  const pages = data.summary.indexable_pages;
  const { mode, max_depth: depth } = data.settings;
  if (mode === 'list' || mode === 'sitemap') return { why: 'named', pages };
  if (data.truncated || data.interrupted || depth != null) return { why: 'cut', pages };
  if (!pages) return { why: 'empty', pages };
  return { why: pages > MOST ? 'large' : '', pages };
}
