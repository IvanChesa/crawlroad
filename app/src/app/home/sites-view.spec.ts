import { KeptCrawl } from '../core/api-types';
import { Site } from '../core/crawls';
import { sitesToShow } from './sites-view';

const site = (name: string, started: string, errors: number): Site => ({
  name,
  crawls: [{ started, summary: { errors } } as KeptCrawl],
});

const SITES = [
  site('b.example', '2026-12-27T10:00:00+01:00', 3),
  // Later than the one before, although its text goes first.
  site('a.example', '2026-12-27T09:30:00+00:00', 0),
  site('shop.example', '2026-12-01T10:00:00+01:00', 9),
];
const names = (...args: Parameters<typeof sitesToShow>) =>
  sitesToShow(...args).map((shown) => shown.name);

describe('the sites', () => {
  it('go in the order that was chosen', () => {
    expect(names(SITES, '', 'last')).toEqual(['a.example', 'b.example', 'shop.example']);
    expect(names(SITES, '', 'errors')).toEqual(['shop.example', 'b.example', 'a.example']);
    expect(names(SITES, '', 'name')).toEqual(['a.example', 'b.example', 'shop.example']);
  });

  it('are searched by their name', () => {
    expect(names(SITES, ' SHOP ', 'last')).toEqual(['shop.example']);
    expect(names(SITES, 'nobody', 'last')).toEqual([]);
  });
});
