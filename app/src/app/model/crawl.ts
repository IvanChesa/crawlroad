// A crawl ready to be drawn. Nothing here depends on the language, except what the program already
// wrote in one: the details of the problems and the errors of the network.
import {
  CrawlData,
  IssueRow,
  LiveRow,
  PageData,
  RuleTold,
  Severity,
  UrlRef,
} from '../core/api-types';

export const SEVERITIES: readonly Severity[] = ['error', 'warning', 'notice'];

/** What the server said, in four groups. */
export type AnswerClass = 'ok' | 'redirect' | 'broken' | 'blocked';
/** The shapes of the map and of the lists: one for each state. */
export type Mark = 'ok' | 'file' | 'note' | 'redirect' | 'warn' | 'broken' | 'blocked';
export type Lens = 'response' | 'issues';

export const SIGN_OF: Record<Severity, Mark> = {
  error: 'broken',
  warning: 'warn',
  notice: 'note',
};

export interface Page extends PageData {
  /** Its position. */
  i: number;
  cls: AnswerClass;
  /** Without the site, when it is of this one. */
  path: string;
  /** Where to search, in lower case. */
  lc: string;
  err: number;
  warn: number;
  note: number;
  /** The more serious, the more it weighs: to sort. */
  weight: number;
  issues: IssueRow[];
  /** Its title when it is only known from the stream. */
  title?: string;
}

export interface Rule {
  /** Its position in the data. */
  i: number;
  code: string;
  severity: Severity;
  title: string;
  meaning: string;
  why: string;
  fix: string;
  rows: IssueRow[];
  /** The URLs with it, once each. */
  pages: number[];
}

/** A row of the map: a number of clicks, or what cannot have one. */
export type BandKey = number | 'unlinked' | 'unlinkedVersions' | 'list' | 'sitemap' | 'external';

export interface Band {
  key: BandKey;
  /** Positions of its pages, in the order in which they are drawn. */
  cells: number[];
}

export interface Crawl {
  origin: string;
  host: string;
  pages: Page[];
  bands: Band[];
  /** Only the URLs of a list or of the sitemaps, without following links. */
  named: 'list' | 'sitemap' | null;
}

export interface FinishedCrawl extends Crawl {
  id: string;
  data: CrawlData;
  rules: Rule[];
  /** The ones that found something, the worst first. */
  found: Rule[];
  quiet: Rule[];
  /** Every page that has a link was asked for. */
  isWhole: boolean;
  htmlPages: number;
}

const HTML = /^(text\/html|application\/xhtml\+xml)/i;

/** An HTML page that could not be read. */
export const isUnreadable = (p: PageData): boolean =>
  !p.x && !p.lo && !!p.e && p.s === 200 && HTML.test(p.ct ?? '');

export const isPage = (p: PageData): boolean => !!p.h || isUnreadable(p);

export function classOf(p: { rb?: boolean; s?: number; e?: unknown }): AnswerClass {
  if (p.rb || (!p.s && !p.e)) return 'blocked';
  if (!p.s || p.s >= 400) return 'broken';
  return p.s >= 300 ? 'redirect' : 'ok';
}

/** A style sheet, a script or a font that no page links to. */
export const isOnlyLoaded = (p: PageData): boolean => !!p.lo && !p.n;

/** What has no place in a search engine: other sites, images and files. */
export const isNotForSearch = (p: Page): boolean =>
  !!p.x || isOnlyLoaded(p) || (!isPage(p) && p.cls === 'ok');

export function markOf(p: Page, lens: Lens): Mark {
  if (lens === 'issues') {
    if (p.err) return 'broken';
    if (p.warn) return 'warn';
    if (p.note) return 'note';
    return isPage(p) ? 'ok' : 'file';
  }
  if (p.cls !== 'ok') return p.cls;
  return isPage(p) ? 'ok' : 'file';
}

/** A URL without what is the same in all the ones of the site. */
export function shortUrl(origin: string, url: string): string {
  if (url === origin) return '/';
  if (url.startsWith(`${origin}/`)) return url.slice(origin.length);
  return url.replace(/^https?:\/\//, '');
}

/** The URL that a reference names. */
export const urlOf = (crawl: Crawl, ref: UrlRef): string =>
  typeof ref === 'number' ? (crawl.pages[ref]?.u ?? '') : ref;

export const pathOf = (crawl: Crawl, ref: UrlRef): string =>
  typeof ref === 'number' ? (crawl.pages[ref]?.path ?? '') : shortUrl(crawl.origin, ref);

const place = (key: BandKey): number => {
  if (typeof key === 'number') return key;
  return { list: 1e4, sitemap: 1e4, unlinked: 1e5, unlinkedVersions: 1e5, external: 1e6 }[key];
};

/** Puts a page in its row, that may be new. The rows stay in order. */
function addToBands(bands: Band[], key: BandKey, page: number): void {
  const there = bands.find((band) => band.key === key);
  if (there) {
    there.cells.push(page);
  } else {
    bands.push({ key, cells: [page] });
    bands.sort((a, b) => place(a.key) - place(b.key));
  }
}

function bandKeyOf(p: PageData, named: Crawl['named'], withVersions: boolean): BandKey {
  if (p.x) return 'external';
  if (named) return named;
  return p.d ?? (withVersions ? 'unlinkedVersions' : 'unlinked');
}

const pageFrom = (origin: string, p: PageData, i: number, title?: string): Page => ({
  ...p,
  i,
  cls: classOf(p),
  path: shortUrl(origin, p.u),
  lc: `${p.u} ${title ?? p.h?.t ?? ''}`.toLowerCase(),
  err: 0,
  warn: 0,
  note: 0,
  weight: 0,
  issues: [],
  title,
});

function originOf(url: string): { origin: string; host: string } {
  try {
    const { origin, host } = new URL(url);
    return { origin, host };
  } catch {
    return { origin: url, host: url };
  }
}

const ruleFrom = ([code, severity, title, meaning, why, fix]: RuleTold, i: number): Rule => ({
  i,
  code,
  severity,
  title,
  meaning,
  why,
  fix,
  rows: [],
  pages: [],
});

/** A crawl that ended, from its data. */
export function finishedCrawl(id: string, data: CrawlData): FinishedCrawl {
  const { origin, host } = originOf(data.seed);
  const pages = data.pages.map((p, i) => pageFrom(origin, p, i));
  const rules = data.rules.map(ruleFrom);
  for (const row of data.issues) {
    const rule = rules[row[0]];
    const page = pages[row[1]];
    rule.rows.push(row);
    if (!page) continue;
    page.issues.push(row);
    if (rule.pages.at(-1) !== page.i && !rule.pages.includes(page.i)) rule.pages.push(page.i);
    if (rule.severity === 'error') page.err++;
    else if (rule.severity === 'warning') page.warn++;
    else page.note++;
  }
  for (const p of pages) p.weight = p.err * 1e8 + p.warn * 1e4 + p.note;

  const mode = data.settings.mode;
  const named = mode === 'list' || mode === 'sitemap' ? mode : null;
  // What nobody links to came from the sitemap, or was named as a version of another page.
  const withVersions = pages.some((p) => !p.x && p.d == null && !p.sm && p.hb);
  const bands: Band[] = [];
  const byUrl = (a: Page, b: Page) => (a.u < b.u ? -1 : 1);
  for (const p of [...pages].sort(byUrl)) addToBands(bands, bandKeyOf(p, named, withVersions), p.i);

  return {
    id,
    data,
    origin,
    host,
    named,
    pages,
    bands,
    rules,
    found: SEVERITIES.flatMap((s) => rules.filter((r) => r.severity === s && r.rows.length)),
    quiet: rules.filter((r) => !r.rows.length),
    isWhole:
      !named &&
      !data.truncated &&
      !data.interrupted &&
      data.settings.max_depth == null &&
      !data.settings.include?.length,
    htmlPages: pages.filter(isPage).length,
  };
}

/**
 * How many pages have a problem, when they are most of the ones of the site: it
 * usually is one thing to fix and not many. Files, redirects and URLs that do
 * not answer are not pages.
 */
export function widespreadOn(crawl: FinishedCrawl, rule: Rule): number | null {
  const n = rule.pages.filter((i) => isPage(crawl.pages[i])).length;
  return n >= 10 && n >= crawl.htmlPages * 0.8 ? n : null;
}

/** A crawl that runs: it starts empty, and the answers are added as they come. */
export function liveCrawl(address: string, mode: CrawlData['settings']['mode']): Crawl {
  const named = mode === 'list' || mode === 'sitemap' ? mode : null;
  return { ...originOf(address), named, pages: [], bands: [] };
}

/** One more answer. Whether it is a page is not known yet: it is enough that it is HTML. */
export function addAnswer(crawl: Crawl, row: LiveRow, error: string | undefined): Page {
  const { t: title, by, e: _error, ...rest } = row;
  const data: PageData = { ...rest, e: error, via: by };
  if (row.s === 200 && HTML.test(row.ct ?? '') && !row.x) data.h = { t: title };
  const page = pageFrom(crawl.origin, data, crawl.pages.length, title);
  crawl.pages.push(page);
  addToBands(crawl.bands, bandKeyOf(page, crawl.named, false), page.i);
  return page;
}

/** Take away the answers from a position on: they will come again. */
export function dropAnswers(crawl: Crawl, from: number): void {
  if (from >= crawl.pages.length) return;
  crawl.pages.length = from;
  for (const band of crawl.bands) band.cells = band.cells.filter((i) => i < from);
  crawl.bands = crawl.bands.filter((band) => band.cells.length);
}
