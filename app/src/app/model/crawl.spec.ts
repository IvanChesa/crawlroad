import { crawlData, page } from '../../testing/crawl';
import {
  addAnswer,
  classOf,
  dropAnswers,
  finishedCrawl,
  liveCrawl,
  markOf,
  shortUrl,
  widespreadOn,
} from './crawl';

describe('a crawl that ended', () => {
  const crawl = finishedCrawl(
    'x',
    crawlData({
      pages: [
        page('/', { d: 0 }),
        page('/lost', { s: 404, d: 2, h: undefined }),
        page('/alone', { d: undefined, sm: true }),
        { u: 'https://b.example/', x: true, s: 200 },
      ],
      issues: [
        [1, 0, []],
        [0, 1, ['Linked from ', 0]],
        [0, 1, ['Again']],
        [0, -1, [], 'https://a.example/robots.txt'],
      ],
    }),
  );

  it('puts the worst problems first, and apart the checks that found nothing', () => {
    expect(crawl.found.map((rule) => rule.code)).toEqual(['broken-page', 'no-title']);
    expect(crawl.quiet.map((rule) => rule.code)).toEqual(['quiet']);
  });

  it('counts each problem, and each URL once', () => {
    const [broken] = crawl.found;
    expect(broken.rows).toHaveLength(3);
    expect(broken.pages).toEqual([1]);
    expect(crawl.pages[1].err).toBe(2);
  });

  it('puts the URLs in rows by their clicks, and the ones without them at the end', () => {
    expect(crawl.bands.map((band) => band.key)).toEqual([0, 2, 'unlinked', 'external']);
  });

  it('says that a version of a page is another way to know a URL that nobody links to', () => {
    const data = crawlData({
      pages: [page('/', { d: 0 }), page('/es', { d: undefined, hb: [0] })],
    });
    expect(finishedCrawl('x', data).bands.at(-1)?.key).toBe('unlinkedVersions');
  });
});

describe('a crawl that runs', () => {
  it('adds the answers to their rows, and can take the last ones away', () => {
    const crawl = liveCrawl('https://a.example/', 'site');
    addAnswer(
      crawl,
      { u: 'https://a.example/', s: 200, ct: 'text/html', d: 0, t: 'Home' },
      undefined,
    );
    addAnswer(
      crawl,
      { u: 'https://a.example/a', s: 301, d: 1, r: 'https://a.example/' },
      undefined,
    );
    addAnswer(crawl, { u: 'https://a.example/b', d: 1 }, 'no answer');
    expect(crawl.bands).toEqual([
      { key: 0, cells: [0] },
      { key: 1, cells: [1, 2] },
    ]);
    expect(crawl.pages.map((p) => markOf(p, 'response'))).toEqual(['ok', 'redirect', 'broken']);
    dropAnswers(crawl, 1);
    expect(crawl.pages).toHaveLength(1);
    expect(crawl.bands).toEqual([{ key: 0, cells: [0] }]);
  });

  it('has a single row when only some URLs are asked for', () => {
    const crawl = liveCrawl('https://a.example/', 'list');
    addAnswer(crawl, { u: 'https://a.example/a', s: 200 }, undefined);
    expect(crawl.bands[0].key).toBe('list');
  });
});

it('tells the answers apart', () => {
  expect(classOf({ s: 200 })).toBe('ok');
  expect(classOf({ s: 308 })).toBe('redirect');
  expect(classOf({ s: 500 })).toBe('broken');
  expect(classOf({ e: 'cut' })).toBe('broken');
  expect(classOf({ rb: true })).toBe('blocked');
  expect(classOf({})).toBe('blocked');
});

it('shortens only the URLs of the site', () => {
  expect(shortUrl('https://a.example', 'https://a.example/x?y')).toBe('/x?y');
  expect(shortUrl('https://a.example', 'https://a.example.evil/x')).toBe('a.example.evil/x');
  expect(shortUrl('https://a.example', 'javascript:alert(1)')).toBe('javascript:alert(1)');
});

describe('a problem that is nearly everywhere', () => {
  const many = (n: number, folder: string, rest = {}) =>
    Array.from({ length: n }, (_, i) => page(`/${folder}/${i}`, rest));
  const lost = { s: 404, h: undefined };
  const found = (crawl: ReturnType<typeof finishedCrawl>) =>
    crawl.found.map((rule) => [rule.code, widespreadOn(crawl, rule)]);

  it('is not one of the URLs that are not pages, even if there are more of them', () => {
    const crawl = finishedCrawl(
      'x',
      crawlData({
        pages: [...many(12, 'page'), ...many(30, 'lost', lost)],
        issues: Array.from({ length: 30 }, (_, i) => [0, 12 + i, []]),
      }),
    );
    expect(crawl.htmlPages).toBe(12);
    expect(found(crawl)).toEqual([['broken-page', null]]);
  });

  it('is counted on the pages that have it, and not on the rest of the URLs', () => {
    const crawl = finishedCrawl(
      'x',
      crawlData({
        pages: [...many(12, 'page'), ...many(5, 'lost', lost)],
        issues: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13].map((i) => [1, i, []]),
      }),
    );
    expect(found(crawl)).toEqual([['no-title', 11]]);
  });
});
