// The drawing of the depth map: a mark for each URL, in rows. All the marks of one kind are a single
// <path>, so that thousands of URLs are a handful of elements.
import { Lens, Mark, Page, markOf } from '../model/crawl';

const round = (v: number): number => Math.round(v * 10) / 10;

function square(x: number, y: number, size: number, side: number): string {
  const gap = (size - side) / 2;
  return `M${round(x + gap)} ${round(y + gap)}h${side}v${side}h${-side}z`;
}

/** The shape of each state in a cell of `s` by `s`. */
const SHAPES: Record<Mark, (x: number, y: number, s: number) => string> = {
  ok: (x, y, s) => square(x, y, s, Math.max(3, Math.round(s * 0.56))),
  file: (x, y, s) => square(x, y, s, Math.max(2, Math.round(s * 0.28))),
  note: (x, y, s) => square(x, y, s, round(Math.max(3, s * 0.5))),
  redirect: (x, y, s) =>
    `M${round(x + s * 0.2)} ${round(y + s * 0.14)}L${round(x + s * 0.88)} ${round(y + s * 0.5)}L${round(x + s * 0.2)} ${round(y + s * 0.86)}z`,
  warn: (x, y, s) =>
    `M${round(x + s * 0.5)} ${round(y + s * 0.12)}L${round(x + s * 0.9)} ${round(y + s * 0.84)}H${round(x + s * 0.1)}z`,
  broken: (x, y, s) =>
    `M${round(x + s * 0.2)} ${round(y + s * 0.2)}L${round(x + s * 0.8)} ${round(y + s * 0.8)}M${round(x + s * 0.8)} ${round(y + s * 0.2)}L${round(x + s * 0.2)} ${round(y + s * 0.8)}`,
  blocked: (x, y, s) => {
    const r = s * 0.31;
    const [cx, cy, d] = [x + s / 2, y + s / 2, round(2 * r)];
    return `M${round(cx - r)} ${round(cy)}a${round(r)} ${round(r)} 0 1 0 ${d} 0a${round(r)} ${round(r)} 0 1 0 ${-d} 0M${round(cx - r * 0.55)} ${round(cy)}h${round(r * 1.1)}`;
  },
};

function strokeOf(mark: Mark, size: number): number | null {
  const thin = Math.max(1.1, size * 0.11);
  const width: Partial<Record<Mark, number>> = {
    note: thin,
    blocked: thin,
    broken: Math.max(1.6, size * 0.2),
    redirect: size >= 12 ? 1 : 0.6,
    warn: size >= 12 ? 1 : 0.6,
  };
  const stroke = width[mark];
  return stroke ? round(stroke) : null;
}

export interface MarkPath {
  className: string;
  d: string;
  stroke: number | null;
}

/** The marks of a row. The ones that are not `lit` are drawn first, and dimmed. */
export function drawRow(
  pages: readonly Page[],
  cells: readonly number[],
  size: number,
  columns: number,
  lens: Lens,
  lit: ReadonlySet<number> | null,
): MarkPath[] {
  const paths = new Map<string, { mark: Mark; d: string[] }>();
  cells.forEach((cell, k) => {
    const mark = markOf(pages[cell], lens);
    const className = lit && !lit.has(cell) ? `m-${mark} dim` : `m-${mark}`;
    let path = paths.get(className);
    if (!path) paths.set(className, (path = { mark, d: [] }));
    path.d.push(SHAPES[mark]((k % columns) * size, Math.floor(k / columns) * size, size));
  });
  return [...paths]
    .sort(([a], [b]) => Number(b.endsWith('dim')) - Number(a.endsWith('dim')))
    .map(([className, { mark, d }]) => ({
      className,
      d: d.join(''),
      stroke: strokeOf(mark, size),
    }));
}

/** One size of mark for the whole map, so that its rows can be compared by eye. */
export function markSize(width: number, total: number): number {
  const most = width < 420 ? 18 : 24;
  return Math.max(6, Math.min(most, Math.floor(Math.sqrt((width * 400) / Math.max(1, total)))));
}

/** While a crawl runs the marks get smaller in a few steps, and not with every URL. */
export const roomFor = (count: number): number =>
  Math.max(120, 2 ** Math.ceil(Math.log2(Math.max(count, 1))));

/** A place in the map: a row, and a mark in it. */
export interface Spot {
  row: number;
  at: number;
}

/** Where a key leads from a place of the map, or `null` if it does nothing there. */
export function moveOnMap(
  key: string,
  withCtrl: boolean,
  now: Spot,
  lengths: readonly number[],
  columns: number,
): Spot | null {
  const { row, at } = now;
  const n = lengths[row];
  const column = at % columns;
  const last = lengths.length - 1;
  const inRow = (to: number, wanted: number): Spot | null =>
    to < 0 || to > last ? null : { row: to, at: Math.min(lengths[to] - 1, wanted) };
  switch (key) {
    case 'ArrowRight':
      return at + 1 < n ? { row, at: at + 1 } : inRow(row + 1, 0);
    case 'ArrowLeft':
      return at > 0 ? { row, at: at - 1 } : inRow(row - 1, Infinity);
    case 'ArrowDown':
      if (at + columns < n) return { row, at: at + columns };
      return inRow(row + 1, column) ?? { row, at: n - 1 };
    case 'ArrowUp': {
      if (at >= columns) return { row, at: at - columns };
      if (!row) return { row, at: 0 };
      const end = lengths[row - 1] - 1;
      const under = Math.floor(end / columns) * columns + column;
      return { row: row - 1, at: under > end ? Math.max(0, under - columns) : under };
    }
    case 'Home':
      return { row: withCtrl ? 0 : row, at: 0 };
    case 'End':
      return withCtrl ? inRow(last, Infinity) : { row, at: n - 1 };
    case 'PageDown':
      return inRow(row + 1, column);
    case 'PageUp':
      return inRow(row - 1, column);
    default:
      return null;
  }
}
