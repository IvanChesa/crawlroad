import { crawlData, page } from '../../testing/crawl';
import { finishedCrawl } from '../model/crawl';
import { columnsFor } from './columns';
import { csvOf } from './csv';
import { Filters, Places, countAnswers, filtered, rowAfter } from './rows';

const ALL: Filters = { text: '', kind: 'all', severity: 'any', only: null };

const crawl = finishedCrawl(
  'c1',
  crawlData({
    pages: [
      page('/', { d: 0, ms: 30, h: { t: 'Página 10' } }),
      page('/b', { s: 404, h: undefined, ms: 5 }),
      page('/a', { h: { t: 'página 9' } }),
      page('/logo.png', { ct: 'image/png', h: undefined, ms: 30 }),
      { u: 'https://b.example/', x: true, s: 200, ct: 'text/html' },
    ],
    issues: [
      [0, 1, []],
      [1, 0, []],
    ],
  }),
);
const paths = (rows: { path: string }[]) => rows.map((p) => p.path);

describe('the rows of the table', () => {
  it('are the ones that match every filter', () => {
    expect(paths(filtered(crawl.pages, { ...ALL, text: ' PÁGINA ' }))).toEqual(['/', '/a']);
    expect(paths(filtered(crawl.pages, { ...ALL, kind: 'file' }))).toEqual(['/logo.png']);
    expect(paths(filtered(crawl.pages, { ...ALL, kind: 'ext' }))).toEqual(['b.example/']);
    expect(paths(filtered(crawl.pages, { ...ALL, severity: 'err' }))).toEqual(['/b']);
    expect(paths(filtered(crawl.pages, { ...ALL, only: new Set([0, 1]), text: '/b' }))).toEqual([
      '/b',
    ]);
  });

  it('are counted by what the server answered', () => {
    expect(countAnswers(crawl.pages)).toEqual({ ok: 4, redirect: 0, broken: 1, blocked: 0 });
  });

  it('go in order, and what has no value goes last both ways', () => {
    const places = new Places(crawl.pages, 'en');
    const by = (key: 'ms' | 'title' | 'issues', direction: 1 | -1) =>
      paths(places.sort(crawl.pages, { by: key, direction }));
    expect(by('ms', 1)).toEqual(['/b', '/', '/logo.png', '/a', 'b.example/']);
    expect(by('ms', -1)).toEqual(['/', '/logo.png', '/b', '/a', 'b.example/']);
    // As people do: 9 goes before 10, and capitals do not count.
    expect(by('title', 1).slice(0, 2)).toEqual(['/a', '/']);
    expect(by('issues', -1).slice(0, 2)).toEqual(['/b', '/']);
  });

  it('are gone through with the keys, without going out', () => {
    expect(rowAfter('ArrowDown', 9, 10, 5)).toBe(9);
    expect(rowAfter('PageUp', 3, 10, 5)).toBe(0);
    expect(rowAfter('End', 3, 10, 5)).toBe(9);
    expect(rowAfter('x', 3, 10, 5)).toBeNull();
  });
});

describe('the columns', () => {
  const keys = (...args: Parameters<typeof columnsFor>) => columnsFor(...args).map((c) => c.key);

  it('are the ones that fit, or the ones that were chosen', () => {
    expect(keys(30, new Set(['size']), false)).toEqual(['url', 'status', 'issues']);
    expect(keys(60, null, false)).toEqual(['url', 'status', 'issues', 'title', 'depth']);
    expect(keys(60, new Set(['size']), false)).toEqual(['url', 'size']);
  });

  it('do not have what is not known while the crawl runs', () => {
    expect(keys(100, null, true)).toEqual(['url', 'status', 'title', 'depth', 'ms']);
  });
});

describe('a table as CSV', () => {
  it('is quoted where it has to be', () => {
    expect(csvOf([['a,b', 'say "hi"', 3, null]])).toBe('"a,b","say ""hi""",3,\n');
  });

  it('has no formulas of the crawled site', () => {
    expect(csvOf([['=HYPERLINK("https://b.example")', '-1+1', '@x', -5]])).toBe(
      `"'=HYPERLINK(""https://b.example"")",'-1+1,'@x,-5\n`,
    );
  });
});
