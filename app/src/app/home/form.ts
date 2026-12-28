import { CrawlOptions, CrawlRequest, Mode } from '../core/api-types';
import { AppWords } from '../words/words';

export type Speed = 'normal' | 'gentle' | 'own';

/** What the form has, as it is written: a number may not be one yet. */
export interface FormValues {
  address: string;
  what: Mode;
  list: string;
  max_urls: string;
  max_depth: string;
  only: string;
  skip: string;
  /** Exact patterns. They are not written here: they come from the crawl that is repeated. */
  include: string[];
  exclude: string[];
  subdomains: boolean;
  speed: Speed;
  at_once: string;
  pause_ms: string;
  timeout_secs: string;
  resources: boolean;
  external: boolean;
  robots: boolean;
  user: string;
  password: string;
  headers: string;
  user_agent: string;
}

const GENTLE = { at_once: 1, pause_ms: 500 };

/** The form for a crawl. What it does not say is as the program starts it. */
export function valuesFrom(request: Partial<CrawlRequest>, defaults: CrawlOptions): FormValues {
  const o = { ...defaults, ...withoutNulls(request) };
  const is = (speed: typeof GENTLE) => o.at_once === speed.at_once && o.pause_ms === speed.pause_ms;
  return {
    address: request.address ?? '',
    what: o.what,
    list: o.list,
    max_urls: String(o.max_urls),
    max_depth: o.max_depth === null ? '' : String(o.max_depth),
    only: o.only.join(' '),
    skip: o.skip.join(' '),
    include: o.include,
    exclude: o.exclude,
    subdomains: o.subdomains,
    speed: is(defaults) ? 'normal' : is(GENTLE) ? 'gentle' : 'own',
    at_once: String(o.at_once),
    pause_ms: String(o.pause_ms),
    timeout_secs: String(o.timeout_secs),
    resources: o.resources,
    external: o.external,
    robots: o.robots,
    user: o.user,
    password: o.password,
    headers: o.headers,
    user_agent: o.user_agent === defaults.user_agent ? '' : o.user_agent,
  };
}

/**
 * What is asked of the program. A number that is not one goes as it is written, for the program to say
 * what is wrong with it. What a list or a sitemap cannot have
 * is left out.
 */
export function requestFrom(
  form: FormValues,
  address: string,
  defaults: CrawlOptions,
): CrawlRequest {
  const own = { at_once: number(form.at_once), pause_ms: number(form.pause_ms) };
  const speed = { normal: defaults, gentle: GENTLE, own }[form.speed];
  const request: CrawlRequest = {
    address,
    what: form.what,
    max_urls: number(form.max_urls),
    subdomains: form.subdomains,
    at_once: speed.at_once,
    pause_ms: speed.pause_ms,
    timeout_secs: number(form.timeout_secs),
    resources: form.resources,
    robots: form.robots,
    user: form.user.trim(),
    password: form.password,
    headers: form.headers,
  };
  if (form.user_agent.trim()) request.user_agent = form.user_agent.trim();
  if (form.what === 'list') {
    request.list = form.list;
  } else {
    request.only = one(form.only);
    request.skip = one(form.skip);
    request.include = form.include;
    request.exclude = form.exclude;
  }
  request.external = form.what === 'site' && form.external;
  if (form.what === 'site' && form.max_depth.trim()) request.max_depth = number(form.max_depth);
  return request;
}

/** The settings in one sentence, so that the options can stay folded. */
export function sentenceOf(form: FormValues, words: AppWords, defaults: CrawlOptions): string {
  const w = words.options.summary;
  const most = Number(form.max_urls) || defaults.max_urls;
  const speed = {
    normal: w.atOnce(defaults.at_once),
    gentle: w.gentle,
    own: w.own(Number(form.at_once) || 0, Number(form.pause_ms) || 0),
  }[form.speed];
  const isSite = form.what === 'site';
  const isList = form.what === 'list';
  const depth = Number(form.max_depth);
  const parts = [
    w.what[form.what],
    w.upTo(most),
    speed,
    !isList && form.only.trim() && w.only(form.only.trim()),
    !isList && form.skip.trim() && w.skip(form.skip.trim()),
    !isList && (form.include.length || form.exclude.length) && w.patterns,
    form.subdomains && w.subdomains,
    isSite && form.max_depth.trim() && Number.isInteger(depth) && w.depth(depth),
  ].filter(Boolean);
  const also = [form.resources && w.resources, isSite && form.external && w.external];
  const alsoText = also.filter(Boolean).join(w.and);
  const robots = form.robots ? w.robots : w.noRobots;
  return `${parts.join(', ')}. ${robots}${alsoText ? w.also(alsoText) : ''}`;
}

const one = (text: string): string[] => (text.trim() ? [text.trim()] : []);

/** The number that is written or, if it is not one, something that the program refuses. */
function number(text: string): number {
  return /^\s*\d+\s*$/.test(text) ? Number(text) : -1;
}

function withoutNulls<T extends object>(object: T): Partial<T> {
  return Object.fromEntries(
    Object.entries(object).filter(([, value]) => value !== null && value !== undefined),
  ) as Partial<T>;
}
