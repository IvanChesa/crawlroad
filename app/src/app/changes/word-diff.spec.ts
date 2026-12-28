import { DiffPiece, wordsApart } from './word-diff';

const told = (pieces: DiffPiece[]) =>
  pieces.map(({ text, isMarked }) => (isMarked ? `[${text}]` : text)).join('');

describe('two texts, word by word', () => {
  it('marks what went and what came', () => {
    const [before, now] = wordsApart('Red shoes for men', 'Red running shoes for women');
    expect(told(before)).toBe('Red shoes for [men]');
    expect(told(now)).toBe('Red [running] shoes for [women]');
  });

  it('joins the marks of words that go together', () => {
    const [, now] = wordsApart('The shop', 'The shop of the town');
    expect(told(now)).toBe('The shop [of the town]');
  });

  it('leaves two texts without anything in common as they are', () => {
    const [before, now] = wordsApart('One two three', 'Four five six');
    expect(told(before)).toBe('One two three');
    expect(told(now)).toBe('Four five six');
  });

  it('does not spend its time on very long ones', () => {
    const long = 'a '.repeat(500);
    expect(wordsApart(long, `${long}b`)[1]).toEqual([{ text: `${long}b`, isMarked: false }]);
  });
});
