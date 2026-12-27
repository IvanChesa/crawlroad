import { crawlData, page } from '../../testing/crawl';
import { finishedCrawl } from '../model/crawl';
import { drawRow, markSize, moveOnMap, roomFor } from './marks';

describe('the keys of the map', () => {
  // Three rows, of 1, 7 and 5 marks, with 3 in each line.
  const go = (key: string, row: number, at: number, withCtrl = false) =>
    moveOnMap(key, withCtrl, { row, at }, [1, 7, 5], 3);

  it('goes from the end of a row to the next one', () => {
    expect(go('ArrowRight', 0, 0)).toEqual({ row: 1, at: 0 });
    expect(go('ArrowLeft', 1, 0)).toEqual({ row: 0, at: 0 });
    expect(go('ArrowLeft', 2, 0)).toEqual({ row: 1, at: 6 });
    expect(go('ArrowRight', 2, 4)).toBeNull();
    expect(go('ArrowLeft', 0, 0)).toBeNull();
  });

  it('keeps the column going up and down', () => {
    expect(go('ArrowDown', 1, 1)).toEqual({ row: 1, at: 4 });
    expect(go('ArrowDown', 1, 5)).toEqual({ row: 2, at: 2 });
    // The last line of the row of above has one mark: it is the line before.
    expect(go('ArrowUp', 2, 2)).toEqual({ row: 1, at: 5 });
    expect(go('ArrowUp', 1, 2)).toEqual({ row: 0, at: 0 });
    expect(go('ArrowDown', 2, 4)).toEqual({ row: 2, at: 4 });
  });

  it('goes to the ends', () => {
    expect(go('Home', 1, 5)).toEqual({ row: 1, at: 0 });
    expect(go('End', 1, 0)).toEqual({ row: 1, at: 6 });
    expect(go('Home', 2, 3, true)).toEqual({ row: 0, at: 0 });
    expect(go('End', 0, 0, true)).toEqual({ row: 2, at: 4 });
    expect(go('PageDown', 0, 0)).toEqual({ row: 1, at: 0 });
    expect(go('PageUp', 0, 0)).toBeNull();
    expect(go('a', 0, 0)).toBeNull();
  });
});

it('draws one path for each kind, and the dimmed ones first', () => {
  const data = crawlData({ pages: [page('/'), page('/a'), page('/b', { s: 404 })] });
  const { pages } = finishedCrawl('x', data);
  const paths = drawRow(pages, [0, 1, 2], 12, 2, 'response', new Set([0]));
  expect(paths.map((path) => path.className)).toEqual(['m-ok dim', 'm-broken dim', 'm-ok']);
});

it('has marks of a size that can be seen', () => {
  expect(markSize(900, 20)).toBe(24);
  expect(markSize(300, 20)).toBe(18);
  expect(markSize(900, 100000)).toBe(6);
  expect([1, 120, 121, 300].map(roomFor)).toEqual([120, 128, 128, 512]);
});
