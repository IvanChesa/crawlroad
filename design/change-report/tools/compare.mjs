// What changed between two crawls: from two `crawl.json` to the data that the
// change report draws. It is the sketch of what `crawlroad diff` has to work
// out (block 4.2); ../README.md describes the result.
//
// The rule it follows everywhere: something is only called new, gone or
// solved when both crawls could have seen it. When one of them could not, it
// goes apart, with the reason. And a problem is not solved because its page
// has gone.

/** Which of the limits people can change each rule compares with. */
const LIMITS_OF = {
  'title-too-long': ['title_max'], 'title-too-short': ['title_min'],
  'description-too-long': ['description_max'], 'description-too-short': ['description_min'],
  'near-duplicate-content': ['near_duplicate_percent'], 'thin-content': ['words_min'],
  'deep-page': ['deep_clicks'], 'few-inlinks': ['inlinks_min', 'inlinks_site_min'],
  'heavy-image': ['image_kb'], 'no-compression': ['uncompressed_kb'], 'short-cache': ['cache_days'],
  'slow-response': ['slow_ms'],
};
const DEFAULTS = {
  title_max: 60, title_min: 20, description_max: 160, description_min: 70, near_duplicate_percent: 90, words_min: 50,
  deep_clicks: 4, inlinks_min: 2, inlinks_site_min: 20, image_kb: 500, uncompressed_kb: 2, cache_days: 7, slow_ms: 2000,
};
/** Rules that look at one page through the rest of the site: with a crawl cut short they say less, or something else. */
const NEED_WHOLE_SITE = new Set([
  'orphan-page', 'deep-page', 'few-inlinks', 'only-nofollow-links', 'not-in-sitemap',
  'duplicate-title', 'duplicate-description', 'duplicate-content', 'near-duplicate-content',
]);
/** Settings that change what is seen, or what the server answers. The rest only change how fast. */
const SETTINGS = [
  'mode', 'max_depth', 'respect_robots', 'use_sitemaps', 'check_external', 'check_resources', 'include_subdomains',
  'include', 'exclude', 'user_agent', 'headers', 'credentials',
];
/** Findings listed of each rule that is still there: the report of the second crawl has them all. */
const STILL_LISTED = 50;

const told = (directives) => (directives ?? '').split(/[,:]/).map((d) => d.trim().toLowerCase()).some((d) => d === 'noindex' || d === 'none');
const canonicalOf = (p) => p.html?.canonical ?? p.canonical_header?.[0] ?? null;

/** The same as `Page::indexability` in src/model.rs. */
export function indexability(p) {
  if (p.blocked_by_robots) return [false, 'blocked by robots.txt'];
  if (p.status >= 300 && p.status <= 399 && p.redirect_to) return [false, 'redirect'];
  if (p.status == null) return [false, 'request failed'];
  if (p.status !== 200) return [false, 'non-200 status'];
  if (told(p.html?.meta_robots) || told(p.x_robots_tag)) return [false, 'noindex'];
  if (p.internal && p.error && /^(text\/html|application\/xhtml\+xml)/i.test(p.content_type ?? '') && !p.loaded) return [false, 'unreadable answer'];
  if (canonicalOf(p) && canonicalOf(p) !== p.url) return [false, 'canonicalised'];
  const refresh = p.html?.meta_refresh;
  if (refresh && refresh.seconds === 0 && refresh.url !== p.url) return [false, 'meta refresh'];
  return [true, ''];
}

/** Drop what says nothing. */
function compact(object) {
  for (const [key, v] of Object.entries(object)) {
    if (v === undefined || v === null || v === false || v === '' || (Array.isArray(v) && !v.length)) delete object[key];
  }
  return object;
}

/** One URL in one of the crawls. */
function row(p, linksIn) {
  if (!p) return null;
  const [ix, why] = indexability(p), canonical = canonicalOf(p);
  return compact({
    s: p.status, e: p.status == null ? p.error : undefined, rb: p.blocked_by_robots,
    ct: p.content_type?.split(';')[0].trim(), pg: !!p.html, r: p.redirect_to,
    ix: p.internal && !!p.html && ix, why: p.internal ? why : undefined,
    c: canonical === p.url ? 1 : canonical,
    t: p.html?.title, ds: p.html?.description, h1: p.html?.h1?.join(' / '), lang: p.html?.lang,
    d: p.depth, n: linksIn[p.url] ?? 0, w: p.html?.word_count, ms: p.response_ms, sm: p.in_sitemap,
  });
}

/** What of a URL is compared. A page that is not read has no title to lose. */
function changesOf(was, now) {
  const out = [];
  const state = (r) => `${r.s ?? ''}|${r.e ? 'e' : ''}|${r.rb ?? ''}`;
  if (state(was) !== state(now)) out.push('status');
  if ((was.r ?? '') !== (now.r ?? '')) out.push('redirect');
  if (!!was.ix !== !!now.ix || (was.why ?? '') !== (now.why ?? '')) out.push('index');
  if (was.pg && now.pg) {
    if ((was.c ?? '') !== (now.c ?? '')) out.push('canonical');
    if ((was.t ?? '') !== (now.t ?? '')) out.push('title');
    if ((was.ds ?? '') !== (now.ds ?? '')) out.push('description');
    if ((was.h1 ?? '') !== (now.h1 ?? '')) out.push('heading');
  }
  return out;
}

const isCut = (crawl) => !!(crawl.truncated || crawl.interrupted);

/** Why `crawl` may not know a URL that the other crawl has, or null when it would have found it. */
function outOfReach(p, crawl, other) {
  const st = crawl.settings;
  if (!p.internal && !st.check_external) return 'external';
  if (p.loaded && !st.check_resources) return 'resources';
  if ((st.mode ?? 'site') !== (other.settings.mode ?? 'site')) return 'mode';
  if (st.max_depth != null && (p.depth == null || p.depth > st.max_depth)) return 'depth';
  if (String(st.include) !== String(other.settings.include) || String(st.exclude) !== String(other.settings.exclude)) return 'filters';
  if (!st.include_subdomains && other.settings.include_subdomains && new URL(p.url).host !== new URL(crawl.seed).host) return 'subdomains';
  if (p.depth == null && !st.use_sitemaps) return 'sitemaps';
  return isCut(crawl) ? 'cut' : null;
}

const limitOf = (crawl, name) => crawl.settings.limits?.[name] ?? DEFAULTS[name];

/** `prev` and `curr` are `{ report, meta }`: a crawl.json, and what it does not say (see crawl.mjs). */
export function compare(prev, curr) {
  const A = prev.report.crawl, B = curr.report.crawl;
  const pagesA = new Map(A.pages.map((p) => [p.url, p])), pagesB = new Map(B.pages.map((p) => [p.url, p]));
  const rulesA = new Map(prev.meta.rules.map((r) => [r[0], r])), rulesB = new Map(curr.meta.rules.map((r) => [r[0], r]));

  // ---- URLs
  const urls = [], at = new Map();
  const record = (url) => {
    if (at.has(url)) return at.get(url);
    const a = pagesA.get(url), b = pagesB.get(url);
    const was = row(a, prev.meta.links_in), now = row(b, curr.meta.links_in);
    const far = !a && b ? outOfReach(b, A, B) : a && !b ? outOfReach(a, B, A) : null;
    const u = compact({
      u: url, x: !(a ?? b)?.internal,
      f: was && now ? undefined : far ? 'unreached' : was ? 'gone' : 'new', far,
      was, now, ch: was && now ? changesOf(was, now) : [],
    });
    at.set(url, urls.push(u) - 1);
    return urls.length - 1;
  };
  let compared = 0, same = 0;
  const road = {
    start: 0, end: 0, same: 0,
    broken: [], noindex: [], blocked: [], canonical: [], unreadable: [], refresh: [], redirect: [], gone: [], away: [],
    back: [], added: [], appeared: [], changed: [],
  };
  const beside = [];
  const EXIT = {
    'non-200 status': 'broken', 'request failed': 'broken', noindex: 'noindex', 'blocked by robots.txt': 'blocked',
    canonicalised: 'canonical', 'unreadable answer': 'unreadable', 'meta refresh': 'refresh', redirect: 'redirect',
  };
  for (const url of [...new Set([...pagesA.keys(), ...pagesB.keys()])].sort()) {
    const a = pagesA.get(url), b = pagesB.get(url);
    const was = !!a && a.internal && !!a.html && indexability(a)[0], now = !!b && b.internal && !!b.html && indexability(b)[0];
    road.start += was;
    road.end += now;
    if (a && b) {
      compared++;
      const changes = changesOf(row(a, {}), row(b, {}));
      if (!changes.length) { same++; if (was) road.same++; continue; }
    }
    const i = record(url), far = urls[i].f === 'unreached';
    if (was && now) road.changed.push(i);
    else if (was) road[b ? EXIT[indexability(b)[1]] : far ? 'away' : 'gone'].push(i);
    else if (now) road[a ? 'back' : far ? 'appeared' : 'added'].push(i);
    else beside.push(i);
  }

  // ---- how each crawl looked
  const differs = [];
  for (const [side, crawl] of [['was', A], ['now', B]]) {
    if (isCut(crawl)) differs.push(compact({ k: 'cut', side, limit: crawl.truncated ? crawl.settings.max_pages : undefined }));
  }
  const added = [...rulesB.keys()].filter((code) => !rulesA.has(code)), removed = [...rulesA.keys()].filter((code) => !rulesB.has(code));
  if (added.length) differs.push({ k: 'rules-added', n: added.length });
  if (removed.length) differs.push({ k: 'rules-removed', n: removed.length });
  for (const name of Object.keys(DEFAULTS)) {
    if (limitOf(A, name) !== limitOf(B, name)) differs.push({ k: 'limit', name, was: limitOf(A, name), now: limitOf(B, name) });
  }
  for (const name of SETTINGS) {
    const plain = (v) => (Array.isArray(v) ? v.join(', ') : v ?? null);
    const [was, now] = [A, B].map((crawl) => plain(crawl.settings[name]));
    // A version says its own name in the User-Agent: that is not a choice of anyone.
    const own = (v) => /^(seo-crawler|crawlroad)\//i.test(v ?? '');
    if ((was || null) !== (now || null) && !(name === 'user_agent' && own(was) && own(now))) differs.push({ k: 'setting', name, was, now });
  }

  // ---- findings
  const order = [...rulesB.values(), ...removed.map((code) => rulesA.get(code))];
  const SEV = ['error', 'warning', 'notice'];
  const rules = order.map((r, i) => [r, i]).sort((x, y) => SEV.indexOf(x[0][1]) - SEV.indexOf(y[0][1]) || x[1] - y[1]).map(([r]) => r);
  const ruleAt = new Map(rules.map((r, i) => [r[0], i]));
  const index = (issues) => {
    const found = new Map();
    for (const issue of issues) if (!found.has(`${issue.code} ${issue.url}`)) found.set(`${issue.code} ${issue.url}`, issue);
    return found;
  };
  const before = index(prev.report.issues), after = index(curr.report.issues);
  /** Why it cannot be said that this finding is new (or solved), or null when it can. */
  const doubt = (issue, otherRules, otherCrawl, otherPages, crawl) => {
    const rule = rulesB.has(issue.code) && rulesA.has(issue.code);
    if (!rule) return otherRules.has(issue.code) ? null : 'rule';
    if ((LIMITS_OF[issue.code] ?? []).some((name) => limitOf(A, name) !== limitOf(B, name))) return 'limit';
    const page = (crawl === A ? pagesA : pagesB).get(issue.url);
    if (page && !otherPages.has(issue.url) && outOfReach(page, otherCrawl, crawl)) return 'unreached';
    if (NEED_WHOLE_SITE.has(issue.code) && (isCut(A) || isCut(B))) return 'partial';
    return null;
  };
  /**
   * A page that was read and is no longer there, or can no longer be indexed,
   * stops being checked. What it had wrong was not fixed: it left with it.
   */
  const leftWithPage = (url) => {
    const a = pagesA.get(url), b = pagesB.get(url);
    if (!a?.internal || !a.html) return false;
    return !b?.html || (indexability(a)[0] && !indexability(b)[0]);
  };
  const findings = { new: [], solved: [], left: [], unsure: [], still: [] };
  const still = new Map();
  for (const [key, issue] of after) {
    const r = ruleAt.get(issue.code);
    if (before.has(key)) {
      if (!still.has(r)) still.set(r, [r, 0, []]);
      const group = still.get(r);
      group[1]++;
      if (group[2].length < STILL_LISTED) group[2].push([record(issue.url), issue.detail]);
      continue;
    }
    const why = doubt(issue, rulesA, A, pagesA, B);
    if (why) findings.unsure.push([r, record(issue.url), issue.detail, why, 'now']);
    else findings.new.push([r, record(issue.url), issue.detail]);
  }
  for (const [key, issue] of before) {
    if (after.has(key)) continue;
    const why = doubt(issue, rulesB, B, pagesB, A), r = ruleAt.get(issue.code);
    if (why) findings.unsure.push([r, record(issue.url), issue.detail, why, 'was']);
    else findings[leftWithPage(issue.url) ? 'left' : 'solved'].push([r, record(issue.url), issue.detail]);
  }
  const byRule = (a, b) => a[0] - b[0] || (urls[a[1]]?.u < urls[b[1]]?.u ? -1 : 1);
  for (const list of [findings.new, findings.solved, findings.left, findings.unsure]) list.sort(byRule);
  findings.still = [...still.values()].sort((a, b) => a[0] - b[0]);

  const used = new Set([...findings.new, ...findings.solved, ...findings.unsure].map(([r]) => r));
  const side = ({ report, meta }) => compact({
    version: report.version, started: report.crawl.started, duration: report.crawl.duration, command: report.crawl.command,
    cut: isCut(report.crawl), limit: report.crawl.truncated ? report.crawl.settings.max_pages : undefined,
    urls: report.summary.internal_urls, external: report.summary.external_urls_checked || undefined,
    pages: report.summary.html_pages, sitemap: report.crawl.sitemap_urls, checks: meta.rules.length,
    found: [report.summary.errors, report.summary.warnings, report.summary.notices],
  });
  return {
    v: 0, seed: B.seed, was: side(prev), now: side(curr), compared, same, differs, road, beside, urls,
    // The texts of the rules that stay the same are in the report of the crawl.
    rules: rules.map((r, i) => (used.has(i) ? r : r.slice(0, 3))),
    findings,
  };
}
