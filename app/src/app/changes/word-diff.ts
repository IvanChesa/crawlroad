export interface DiffPiece {
  text: string;
  /** It is only in this one of the two texts. */
  isMarked: boolean;
}

/** From here on, comparing word by word takes too long for what it says. */
const TOO_MANY = 40_000;
/** With less than this in common they are two different texts, and marks would only be noise. */
const ALIKE = 0.3;

const isSpace = (word: string): boolean => !word.trim();

/** Two texts with the words that went and the ones that came. */
export function wordsApart(before: string, now: string): [DiffPiece[], DiffPiece[]] {
  const [a, b] = [before, now].map((text) => text.match(/\s+|\S+/g) ?? []);
  const whole = (text: string): DiffPiece[] => (text ? [{ text, isMarked: false }] : []);
  if (a.length * b.length > TOO_MANY) return [whole(before), whole(now)];

  const [keptA, keptB] = inCommon(a, b);
  const words = (list: string[]) => list.filter((word) => !isSpace(word)).length;
  const same = a.filter((word, i) => keptA.has(i) && !isSpace(word)).length;
  if (same < ALIKE * Math.min(words(a), words(b))) return [whole(before), whole(now)];
  return [marked(a, keptA), marked(b, keptB)];
}

/** The positions of the longest list of words that is in both, in the same order. */
function inCommon(a: string[], b: string[]): [Set<number>, Set<number>] {
  const longest = Array.from({ length: a.length + 1 }, () => new Uint16Array(b.length + 1));
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      longest[i][j] =
        a[i] === b[j] ? longest[i + 1][j + 1] + 1 : Math.max(longest[i + 1][j], longest[i][j + 1]);
    }
  }
  const kept: [Set<number>, Set<number>] = [new Set(), new Set()];
  for (let i = 0, j = 0; i < a.length && j < b.length;) {
    if (a[i] === b[j]) {
      kept[0].add(i++);
      kept[1].add(j++);
    } else if (longest[i + 1][j] >= longest[i][j + 1]) i++;
    else j++;
  }
  return kept;
}

/** Joins the words that go together. A space between two marked words is of the mark. */
function marked(words: string[], kept: Set<number>): DiffPiece[] {
  const pieces: DiffPiece[] = [];
  words.forEach((text, i) => {
    const before = pieces.at(-1);
    const isMarked = isSpace(text)
      ? !!before?.isMarked && i + 1 < words.length && !kept.has(i + 1)
      : !kept.has(i);
    if (before && before.isMarked === isMarked) before.text += text;
    else pieces.push({ text, isMarked });
  });
  return pieces;
}
