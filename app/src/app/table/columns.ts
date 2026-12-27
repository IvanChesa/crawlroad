// The columns of the table of all the URLs: what each one is worth, how it is sorted and how wide it is.
import { Page, isNotForSearch, isOnlyLoaded } from '../model/crawl';

export type ColumnKey =
  | 'url'
  | 'status'
  | 'issues'
  | 'title'
  | 'index'
  | 'depth'
  | 'inl'
  | 'ms'
  | 'size'
  | 'words'
  | 'score'
  | 'desc'
  | 'type';

type Value = string | number | null | undefined;

export interface Column {
  key: ColumnKey;
  width: string;
  /** From how many rem of table it is there without asking for it. Without it, only by hand. */
  room?: number;
  isNumber?: boolean;
  /** Sorted by words, as people do, and not letter by letter. */
  isText?: boolean;
  /** In which direction it is sorted first: -1 when the large ones are the ones that matter. */
  first?: -1;
  /** What it is sorted by. What has no value always goes last. */
  value: (p: Page) => Value;
}

/** What nobody can link to has no number of links. */
export const linksIn = (p: Page): number | null => (isOnlyLoaded(p) ? null : (p.n ?? 0));

export const COLUMNS: readonly Column[] = [
  { key: 'url', width: 'minmax(16rem, 2.4fr)', room: 0, value: (p) => p.u },
  { key: 'status', width: '7.5rem', room: 0, value: (p) => p.s },
  { key: 'issues', width: '8.5rem', room: 0, first: -1, value: (p) => p.weight },
  {
    key: 'title',
    width: 'minmax(14rem, 2fr)',
    room: 58,
    isText: true,
    value: (p) => p.h?.t ?? p.title,
  },
  {
    key: 'index',
    width: '10rem',
    room: 70,
    value: (p) => (isNotForSearch(p) ? null : p.ix ? 0 : 1),
  },
  { key: 'depth', width: '5.5rem', room: 44, isNumber: true, value: (p) => p.d },
  { key: 'inl', width: '6.5rem', room: 78, isNumber: true, first: -1, value: linksIn },
  { key: 'ms', width: '5.5rem', room: 84, isNumber: true, first: -1, value: (p) => p.ms },
  { key: 'size', width: '6rem', isNumber: true, first: -1, value: (p) => p.b },
  { key: 'words', width: '6rem', isNumber: true, value: (p) => p.h?.w },
  { key: 'score', width: '6.5rem', isNumber: true, first: -1, value: (p) => p.ls },
  { key: 'desc', width: 'minmax(14rem, 2fr)', isText: true, value: (p) => p.h?.ds },
  { key: 'type', width: '9rem', value: (p) => p.ct },
];

/** On a narrow screen a row has two lines, and these. */
const COMPACT: readonly ColumnKey[] = ['url', 'status', 'issues'];
/** While the crawl runs nobody knows them. */
const ONLY_AT_THE_END: readonly ColumnKey[] = ['issues', 'index', 'inl', 'words', 'score', 'desc'];

/** Under this many rem the rows have two lines. */
export const COMPACT_UNDER = 40;

/** The columns on screen: the ones chosen by hand or, until then, the ones that fit. */
export function columnsFor(
  room: number,
  chosen: ReadonlySet<ColumnKey> | null,
  isLive: boolean,
): Column[] {
  return COLUMNS.filter(({ key, room: needed }) => {
    if (isLive && ONLY_AT_THE_END.includes(key)) return false;
    if (room < COMPACT_UNDER) return COMPACT.includes(key);
    if (key === 'url') return true;
    return chosen ? chosen.has(key) : needed !== undefined && room >= needed;
  });
}

/** The ones that can be chosen. The URL is always there. */
export const columnsToChoose = (isLive: boolean): Column[] =>
  COLUMNS.filter(({ key }) => key !== 'url' && !(isLive && ONLY_AT_THE_END.includes(key)));
