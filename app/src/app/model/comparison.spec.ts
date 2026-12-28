import { ChangesData } from '../core/api-types';
import { comparisonOf, scoreOf, totalsOf } from './comparison';

const data = {
  counts: { start: 10, end: 9, straight: 5, compared: 9, same: 5 },
  steps: [
    { k: 'broken', t: '', list: [0, 1] },
    { k: 'added', t: '', list: [2] },
  ],
  urls: [{ u: 'https://a.example/1' }, { u: 'https://a.example/2' }],
  rules: [
    ['no-title', 'warning', 'No title'],
    ['broken-page', 'error', 'Broken page'],
  ],
  problems: {
    new: [
      [0, 0, []],
      [1, 0, []],
      [1, 1, []],
    ],
    solved: [[0, 1, []]],
    left: [],
    unsure: [],
    still: [[0, 7, []]],
  },
} as unknown as ChangesData;

describe('a comparison', () => {
  it('groups the problems by check, the most serious first', () => {
    const { fresh, solved } = comparisonOf('b1', data);
    expect(fresh.map(({ code, count }) => [code, count])).toEqual([
      ['broken-page', 2],
      ['no-title', 1],
    ]);
    expect([...solved[0].urls]).toEqual(['https://a.example/2']);
  });

  it('counts what is new, what was solved and what goes on', () => {
    expect(scoreOf(comparisonOf('b1', data))).toEqual({
      error: [2, 0, 0],
      warning: [1, 1, 7],
      notice: [0, 0, 0],
    });
  });

  it('carries the pages that can be indexed from one crawl to the other', () => {
    expect(totalsOf(data)).toEqual([8, 9]);
  });
});
