import { UrlRef } from '../core/api-types';
import { Crawl, Page } from '../model/crawl';

const MOST_HOPS = 12;
const MOST_CLICKS = 40;

/** Where a redirect leads, one step after another. */
export function hopsOf(crawl: Crawl, page: Page): { to: UrlRef[]; isLoop: boolean } {
  const to: UrlRef[] = [];
  const seen = new Set([page.i]);
  let now: Page | undefined = page;
  while (now?.r != null && to.length < MOST_HOPS) {
    to.push(now.r);
    if (typeof now.r !== 'number') break;
    if (seen.has(now.r)) return { to, isLoop: true };
    seen.add(now.r);
    now = crawl.pages[now.r];
  }
  return { to, isLoop: false };
}

/** A shortest way from the start page, with this one at the end. Empty if there is none. */
export function wayTo(crawl: Crawl, page: Page): Page[] {
  const way = [page];
  while (way[0].via != null && way.length <= MOST_CLICKS) {
    const before = crawl.pages[way[0].via];
    if (!before) break;
    way.unshift(before);
  }
  return way.length > 1 ? way : [];
}

/** The URLs that lead to one that no page links to: that is how it was reached. */
export const redirectingTo = (crawl: Crawl, page: Page): Page[] =>
  page.n
    ? []
    : crawl.pages.filter((p) => p !== page && (p.r === page.i || p.h?.rf?.[1] === page.i));
