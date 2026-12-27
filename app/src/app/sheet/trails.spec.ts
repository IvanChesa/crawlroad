import { crawlData, page } from '../../testing/crawl';
import { finishedCrawl } from '../model/crawl';
import { hopsOf, redirectingTo, wayTo } from './trails';

const crawl = finishedCrawl(
  'x',
  crawlData({
    pages: [
      page('/', { d: 0 }),
      page('/a', { d: 1, via: 0, s: 301, r: 2 }),
      page('/b', { d: 2, via: 1, s: 301, r: 1 }),
      page('/c', { d: 1, via: 0, s: 301, r: 'https://b.example/' }),
      page('/d', { d: 3, via: 2 }),
    ],
  }),
);

it('follows a redirect until it leaves the site or comes back', () => {
  expect(hopsOf(crawl, crawl.pages[1])).toEqual({ to: [2, 1], isLoop: true });
  expect(hopsOf(crawl, crawl.pages[3])).toEqual({ to: ['https://b.example/'], isLoop: false });
  expect(hopsOf(crawl, crawl.pages[0])).toEqual({ to: [], isLoop: false });
});

it('tells the way from the start page', () => {
  expect(wayTo(crawl, crawl.pages[4]).map((p) => p.path)).toEqual(['/', '/a', '/b', '/d']);
  expect(wayTo(crawl, crawl.pages[0])).toEqual([]);
});

it('knows who redirects to a URL', () => {
  expect(redirectingTo(crawl, crawl.pages[2]).map((p) => p.path)).toEqual(['/a']);
});
