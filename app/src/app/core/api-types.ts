// What the local server says. docs/API.md is the contract; what each key means is there.

export type Lang = 'en' | 'es';
/** The same thing said in the two languages. */
export type Both = Record<Lang, string>;
export type Severity = 'error' | 'warning' | 'notice';

export interface Refusal {
  code: string;
  message: Both;
  field?: string;
  line?: number;
  least?: number;
  most?: number;
  job?: string;
  crawl?: string;
  detail?: string;
}

/** `site` follows the links. The other two only ask for the URLs that they are given. */
export type Mode = 'site' | 'list' | 'sitemap';

/** The options of a crawl. The address goes apart. */
export interface CrawlOptions {
  what: Mode;
  list: string;
  max_urls: number;
  max_depth: number | null;
  only: string[];
  skip: string[];
  include: string[];
  exclude: string[];
  subdomains: boolean;
  at_once: number;
  pause_ms: number;
  timeout_secs: number;
  sitemaps: boolean;
  resources: boolean;
  external: boolean;
  robots: boolean;
  user: string;
  password: string;
  headers: string;
  user_agent: string;
}

export type CrawlRequest = Partial<CrawlOptions> & { address: string };

export interface About {
  version: string;
  folder: string;
  /** How many checks there are. */
  checks: number;
  defaults: CrawlOptions;
  limits: { at_once: number; note: number; crawl_bytes: number };
}

/** The settings that a crawl was made with, as `crawl.json` keeps them. */
export interface Settings {
  concurrency: number;
  delay_ms: number;
  max_pages: number;
  max_depth: number | null;
  timeout_secs: number;
  user_agent: string;
  respect_robots: boolean;
  use_sitemaps: boolean;
  check_external: boolean;
  check_resources: boolean;
  include_subdomains: boolean;
  include: string[];
  exclude: string[];
  credentials: boolean;
  mode?: Mode;
  list_urls?: number;
  headers?: string[];
  config_file?: boolean;
  disabled_rules?: string[];
  limits?: Record<string, unknown>;
  extract?: { name: string }[];
}

export interface Told {
  address: string;
  site: string;
  command: string;
  config: string | null;
  settings: Settings;
}

/** What a crawl would be. */
export interface Checked extends Told {
  /** Where the settings file of this site is, or would be. */
  config_path: string;
}

// ---------------------------------------------------------------- the stream

export interface JobTold extends Told {
  id: string;
  started: string;
  from: number;
}

/** An answer as it comes. The keys are the ones of `PageData`. */
export interface LiveRow {
  u: string;
  x?: boolean;
  s?: number;
  e?: Both;
  rb?: boolean;
  r?: string;
  ct?: string;
  d?: number;
  ms?: number;
  b?: number;
  t?: string;
  by?: number;
}

export type Phase = 'start' | 'pages' | 'unlinked' | 'resources' | 'checks' | 'end';

export interface Progress {
  phase: Phase;
  stopping: boolean;
  done: number;
  queued: number;
  broken: number;
  redirects: number;
  blocked: number;
  seconds: number;
}

export type ShutWhy =
  | 'no_such_domain'
  | 'refused'
  | 'timed_out'
  | 'cut'
  | 'no_answer'
  | 'certificate'
  | 'status'
  | 'robots'
  | 'elsewhere'
  | 'not_a_page';

export interface Shut {
  kind: 'shut';
  why: ShutWhy;
  url: string;
  status: number | null;
  to: string | null;
  error: Both | null;
}

export type Outcome =
  | { kind: 'kept'; crawl: string }
  | { kind: 'thrown_away' }
  | Shut
  | { kind: 'failed'; error: Refusal };

export type StreamMessage =
  | { type: 'now'; crawls: number; job: JobTold | null }
  | ({ type: 'progress' } & Progress)
  | { type: 'urls'; from: number; rows: LiveRow[] }
  | { type: 'ended'; outcome: Outcome }
  | { type: 'crawls'; crawls: number }
  | { type: 'beat' }
  | { type: 'again' }
  | { type: 'closing' };

// ---------------------------------------------------------------- the kept crawls

export interface Summary {
  urls: number;
  internal_urls: number;
  html_pages: number;
  indexable_pages: number;
  redirects: number;
  client_errors: number;
  server_errors: number;
  failed_requests: number;
  blocked_by_robots: number;
  external_urls_checked: number;
  errors: number;
  warnings: number;
  notices: number;
}

export type Verdict = 'same' | 'calm' | 'better' | 'mixed' | 'worse';
/** What was not kept, and somebody has to write again to repeat a crawl. */
export type Missing = 'password' | 'headers' | 'list' | 'config';

export interface KeptCrawl {
  id: string;
  site: string;
  folder: string;
  address: string;
  started: string;
  duration_ms: number;
  version: string;
  truncated: boolean;
  interrupted: boolean;
  bytes: number;
  summary: Summary;
  problems: { code: string; severity: Severity; count: number }[];
  note: string;
  looked_at: string[];
  previous: string | null;
  change: { since: string; verdict: Verdict; says: Both } | null;
  again: { options: CrawlRequest; missing: Missing[]; headers: string[] };
}

export interface Listing {
  bytes: number;
  crawls: KeptCrawl[];
  unreadable: { folder: string; bytes: number; why: string }[];
  pending: number;
}

// ---------------------------------------------------------------- the data of a crawl

/** Our words, a URL by its position, another URL, or words of the site. */
export type Piece = string | number | [string] | { q: string };
/** A URL: its position in `pages`, or itself when it is not there. */
export type UrlRef = number | string;
export type RuleTold = [
  code: string,
  severity: Severity,
  title: string,
  meaning: string,
  why: string,
  fix: string,
];
/** A check that could not look. */
export type NotRun = [code: string, severity: Severity, title: string];
/** 1 is the page itself. */
export type Canonical = 1 | string;
export type IssueRow = [rule: number, page: number, detail: Piece[], url?: string];
export type LinkIn = [page: number, text: string, image?: number, nofollow?: number];
export type VersionRow = [code: string, target: UrlRef, where: number];
export type Extracted = [values: string[], total: number] | null;

export interface HtmlData {
  t?: string;
  tl?: number;
  tn?: number;
  ds?: string;
  dl?: number;
  dn?: number;
  h1?: string[];
  hn?: number;
  h2?: number;
  mr?: string;
  rf?: [seconds: number, to: UrlRef];
  vp?: number;
  c?: Canonical;
  cn?: number;
  lang?: string;
  w?: number;
  img?: number;
  alt?: number;
  ld?: number;
  lx?: number;
  lu?: number;
  lt?: string[];
  og?: boolean;
  mx?: number;
  li?: number;
  le?: number;
}

export interface PageData {
  u: string;
  x?: boolean;
  s?: number;
  e?: string;
  ct?: string;
  b?: number;
  z?: string;
  zb?: number;
  ms?: number;
  cc?: string;
  xr?: string;
  r?: UrlRef;
  d?: number;
  rb?: boolean;
  sm?: boolean;
  ix?: boolean;
  why?: string;
  n?: number;
  in?: LinkIn[];
  ls?: number;
  via?: number;
  ch?: Canonical[];
  hl?: VersionRow[];
  hln?: number;
  hb?: number[];
  hbn?: number;
  lo?: { kind: 'stylesheet' | 'script' | 'font'; n: number; eg: UrlRef; css?: UrlRef };
  xt?: Extracted[];
  h?: HtmlData;
}

export interface CrawlData {
  v: number;
  tool: string;
  version: string;
  seed: string;
  started: string;
  duration: number;
  command: string;
  config: [name: string, text: string] | null;
  list_file?: string | null;
  headers_file?: string | null;
  settings: Settings;
  truncated: boolean;
  interrupted: boolean;
  robots: { url: string; status: number | null; crawl_delay_secs?: number | null } | null;
  sitemaps: {
    url: string;
    status: number | null;
    is_index: boolean;
    entries: number;
    error?: string | null;
  }[];
  sitemap_urls: number;
  summary: Summary;
  limits: {
    title: [number, number];
    description: [number, number];
    slow_ms: number;
    deep_clicks: number;
  };
  rules: RuleTold[];
  not_run: NotRun[];
  issues: IssueRow[];
  pages: PageData[];
}

// ---------------------------------------------------------------- what has changed

export interface ChangeSide {
  version: string;
  started: string;
  duration: number;
  command: string;
  cut?: boolean;
  limit?: number;
  urls: number;
  external: number;
  pages: number;
  sitemap: number;
  checks: number;
  found: [errors: number, warnings: number, notices: number];
}

export type ChangedField =
  'status' | 'redirect' | 'index' | 'canonical' | 'title' | 'description' | 'heading';

/** How a URL was, or how it is. The keys are the ones of `PageData`. */
export interface ChangedState {
  s?: number;
  e?: string;
  rb?: boolean;
  /** It was read as a page. */
  pg?: boolean;
  r?: string;
  ix?: boolean;
  why?: string;
  c?: Canonical;
  t?: string;
  ds?: string;
  h1?: string;
  lang?: string;
  d?: number;
  n?: number;
  w?: number;
  ms?: number;
  sm?: boolean;
}

export interface ChangedUrl {
  u: string;
  x?: boolean;
  /** No crawl asked for it. */
  o?: boolean;
  /** What happened to it. */
  k?: string;
  /** 1 if a crawl did not get there, 2 if it did not check it. */
  un?: number;
  ch?: ChangedField[];
  was?: ChangedState;
  now?: ChangedState;
}

/** A stretch of the road: what happened, and to which `urls`. */
export interface ChangeStep {
  k: string;
  t: string;
  why?: string;
  list: number[];
}

export type ChangedRule = [code: string, severity: Severity, title: string, ...rest: string[]];
export type ChangedProblem = [rule: number, url: number, detail: Piece[]];

export interface ChangesData {
  v: number;
  tool: string;
  version: string;
  seed: string;
  was: ChangeSide;
  now: ChangeSide;
  verdict: Verdict;
  says: string;
  facts: string;
  apart: string;
  differs: { k: string; what: string; so: string; row?: [string, string, string] }[];
  counts: { start: number; end: number; straight: number; compared: number; same: number };
  steps: ChangeStep[];
  changed: number[];
  beside: number[];
  urls: ChangedUrl[];
  rules: ChangedRule[];
  problems: {
    new: ChangedProblem[];
    solved: ChangedProblem[];
    left: ChangedProblem[];
    unsure: [problem: ChangedProblem, doubt: number, side: number][];
    still: [rule: number, count: number, first: ChangedProblem[]][];
  };
  doubts: { t: string; why: string }[];
  again: string;
}

// ---------------------------------------------------------------- the files

export type FileKind =
  | 'report'
  | 'changes'
  | 'pages'
  | 'links'
  | 'issues'
  | 'extracted'
  | 'changes_table'
  | 'crawl'
  | 'sitemap';

export interface FileAddress {
  /** To see it. */
  url: string;
  /** To save it. */
  save: string;
  name: string;
}
