// Which URLs are in the table and in which order. It runs with every key of the search, so that what
// can be worked out once is worked out once.
import { AnswerClass, Page, isPage } from '../model/crawl';
import { COLUMNS, Column, ColumnKey } from './columns';

export type KindFilter = 'all' | 'page' | 'file' | 'ext';
export type SeverityFilter = 'any' | 'err' | 'warn' | 'note' | 'none';

export interface Filters {
  text: string;
  kind: KindFilter;
  severity: SeverityFilter;
  /** The URLs with a problem, when only those are wanted. */
  only: ReadonlySet<number> | null;
}

export interface Order {
  /** `arrival` is the order of the answers, while the crawl runs. */
  by: ColumnKey | 'arrival';
  direction: 1 | -1;
}

const IS_KIND: Record<Exclude<KindFilter, 'all'>, (p: Page) => boolean> = {
  page: isPage,
  file: (p) => !p.x && !isPage(p) && p.cls === 'ok',
  ext: (p) => !!p.x,
};
const HAS: Record<Exclude<SeverityFilter, 'any'>, (p: Page) => boolean> = {
  err: (p) => p.err > 0,
  warn: (p) => p.warn > 0,
  note: (p) => p.note > 0,
  none: (p) => !p.weight,
};

export function filtered(pages: readonly Page[], filters: Filters): Page[] {
  const { kind, severity, only } = filters;
  const text = filters.text.trim().toLowerCase();
  const isKind = kind === 'all' ? null : IS_KIND[kind];
  const has = severity === 'any' ? null : HAS[severity];
  return pages.filter(
    (p) =>
      (!isKind || isKind(p)) &&
      (!has || has(p)) &&
      (!only || only.has(p.i)) &&
      (!text || p.lc.includes(text)),
  );
}

/** How many there are of each answer, for the buttons that filter by it. */
export function countAnswers(rows: readonly Page[]): Record<AnswerClass, number> {
  const counts = { ok: 0, redirect: 0, broken: 0, blocked: 0 };
  for (const p of rows) counts[p.cls]++;
  return counts;
}

/**
 * The place of each URL when a crawl is sorted by a column, from the lowest to the highest. The same
 * value is the same place, and what has none is at infinity.
 */
function placesBy(pages: readonly Page[], column: Column, lang: string): Float64Array {
  const { compare: inWords } = new Intl.Collator(lang, { numeric: true, sensitivity: 'base' });
  const compare = (a: string | number, b: string | number): number => {
    if (typeof a === 'number' && typeof b === 'number') return a - b;
    if (column.isText) return inWords(String(a), String(b));
    return a < b ? -1 : a > b ? 1 : 0;
  };
  const places = new Float64Array(pages.length).fill(Infinity);
  const known = pages.flatMap((p) => {
    const value = column.value(p);
    return value == null ? [] : [{ value, i: p.i }];
  });
  known.sort((a, b) => compare(a.value, b.value));
  let place = 0;
  known.forEach(({ value, i }, k) => {
    if (k && compare(known[k - 1].value, value)) place++;
    places[i] = place;
  });
  return places;
}

/** The order of the pages of a crawl by each column, once each. */
export class Places {
  private readonly known = new Map<string, Float64Array>();

  constructor(
    private readonly pages: readonly Page[],
    private readonly lang: string,
  ) {}

  private by(key: ColumnKey): Float64Array {
    let places = this.known.get(key);
    if (!places) {
      const column = COLUMNS.find((c) => c.key === key) as Column;
      places = placesBy(this.pages, column, this.lang);
      this.known.set(key, places);
    }
    return places;
  }

  /** What has no value goes last in the two directions, and what is the same goes by its URL. */
  sort(rows: readonly Page[], { by, direction }: Order): Page[] {
    if (by === 'arrival') return [...rows];
    const [places, urls] = [this.by(by), this.by('url')];
    return [...rows].sort((a, b) => {
      const [x, y] = [places[a.i], places[b.i]];
      if (x === y) return urls[a.i] - urls[b.i];
      if (x === Infinity) return 1;
      if (y === Infinity) return -1;
      return direction * (x - y);
    });
  }
}

/** Where a key takes the row that is marked. Nothing if that key does something else. */
export function rowAfter(key: string, at: number, total: number, aScreen: number): number | null {
  const to = {
    ArrowDown: at + 1,
    ArrowUp: at - 1,
    PageDown: at + aScreen,
    PageUp: at - aScreen,
    Home: 0,
    End: total - 1,
  }[key];
  return to === undefined ? null : Math.max(0, Math.min(total - 1, to));
}
