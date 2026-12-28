import { FinishedCrawl } from '../model/crawl';

/** The boxes of a crawl, in the order in which the road crosses them. Each one is its address. */
export function boxesOf(crawl: FinishedCrawl, canCompare: boolean): string[] {
  return [
    'map',
    'urls',
    ...(canCompare ? ['changes'] : []),
    ...crawl.found.map((rule) => `problem/${rule.code}`),
    'quiet',
    ...(crawl.data.not_run.length ? ['not-run'] : []),
    'finish',
  ];
}
