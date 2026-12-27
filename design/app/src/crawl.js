// ------------------------------------------------------------ the crawls
const DATA = JSON.parse($('#data').textContent);

/** The crawls that are kept, the newest first. `note` is what somebody wrote to recognise it. */
const KEPT = [
  { key: 'shop-3', since: 'shop-1' },
  { key: 'shop-2', since: 'shop-1' },
  { key: 'shop-1', note: ['Before the redesign', 'Antes del rediseño'] },
  { key: 'ivanchesa-clean', since: 'ivanchesa' },
  { key: 'ivanchesa' },
];
/** Those that are open in the application but not kept: the ones that did not get in. */
const DOORS = { 'door-403': 1, 'door-robots': 1, 'door-refused': 1, 'door-dns': 1 };

const models = {}; // the crawls that are not in DATA: the large one and those that were stopped
const cache = new Map();
/** A crawl ready to be drawn, in the language of the application. */
function crawlOf(key) {
  const id = `${key} ${LANG}`;
  if (!cache.has(id)) cache.set(id, prepare(key, local(models[key] ?? DATA.crawls[key])));
  return cache.get(id);
}
const rawOf = (key) => models[key] ?? DATA.crawls[key];
const keptOf = (key) => KEPT.find((k) => k.key === key);

const unreadable = (p) => !p.x && !p.lo && !!p.e && p.s === 200 && /^(text\/html|application\/xhtml\+xml)/i.test(p.ct ?? '');
const isPage = (p) => !!p.h || unreadable(p);
const classOf = (p) => (p.rb || (!p.s && !p.e) ? 'blocked' : !p.s || p.s >= 400 ? 'broken' : p.s >= 300 ? 'redirect' : 'ok');

function prepare(key, m) {
  const { origin, host } = new URL(m.seed);
  const C = { key, m, origin, host, pages: m.pages, index: new Map(), bands: [], live: false };
  C.rules = m.rules.map((code, i) => {
    const [sev, title, ...explain] = local(DATA.rules[code]);
    return { i, code, sev, title, explain, rows: [], pages: [] };
  });
  C.pages.forEach((p, i) => {
    Object.assign(p, { i, err: 0, warn: 0, note: 0, iss: [], cls: classOf(p), path: shortOf(C, p.u) });
    p.lc = `${p.u} ${p.h?.t ?? ''}`.toLowerCase();
    C.index.set(p.u, i);
  });
  for (const row of m.issues) {
    const rule = C.rules[row[0]], p = C.pages[row[1]];
    rule.rows.push(row);
    if (p) { p[SEV_KEY[rule.sev]]++; p.iss.push(row); rule.pages.push(row[1]); }
  }
  for (const p of C.pages) p.w8 = p.err * 1e8 + p.warn * 1e4 + p.note;
  C.found = C.rules.filter((r) => r.rows.length && !DOORS[key]).sort((a, b) => SEV.indexOf(a.sev) - SEV.indexOf(b.sev));
  C.quiet = C.rules.filter((r) => !r.rows.length);
  C.bands = bandsOf(C, C.pages.map((p) => p.i), true);
  C.htmlPages = C.pages.filter(isPage).length;
  return C;
}
const shortOf = (C, u) => (u.startsWith(C.origin + '/') ? u.slice(C.origin.length) : u === C.origin ? '/' : u.replace(/^https?:\/\//, ''));

/** The rows of the map: one per number of clicks, then what no page links to and what is on other sites. */
function bandsOf(C, order, sorted) {
  const rows = new Map();
  for (const i of order) {
    const p = C.pages[i], key = p.x ? 'external' : p.d ?? 'unlinked';
    if (!rows.has(key)) rows.set(key, []);
    rows.get(key).push(i);
  }
  const place = (key) => (key === 'external' ? 1e6 : key === 'unlinked' ? 1e5 : key);
  const byUrl = (a, b) => (C.pages[a].u < C.pages[b].u ? -1 : 1);
  return [...rows].sort(([a], [b]) => place(a) - place(b)).map(([key, cells]) => bandOf(key, sorted ? cells.sort(byUrl) : cells));
}
const bandOf = (key, cells) => ({ key, cells, at: 0, name: key === 0 ? T.startPage : typeof key === 'number' ? T.clicksFromStart(key) : T[key].name });

// ------------------------------------------------------------ words about a URL
const statusText = (p) => (p.s ? `${p.s}${T.reasons[p.s] ? ' ' + T.reasons[p.s] : ''}` : p.rb ? T.blocked : p.e ? T.noAnswer : T.notRequested);
const statusShort = (p) => (p.s ? String(p.s) : p.rb ? T.blockedShort : p.e ? T.noAnswerShort : T.notRequestedShort);
const kindOf = (p) => T.kinds[
  p.lo && p.cls !== 'redirect' ? p.lo.kind : p.x ? 'external' : isPage(p) ? 'page' : p.cls === 'redirect' ? 'redirect' : p.cls !== 'ok' || !p.ct ? 'url'
  : p.ct.startsWith('image/') ? 'image' : p.ct === 'application/pdf' ? 'pdf' : p.ct.startsWith('text/html') ? 'page' : 'file'];
/** What is said of a URL where a page would show its title. */
const aboutOf = (C, p) =>
  p.r != null ? T.redirectsTo(typeof p.r === 'number' ? C.pages[p.r].path : shortOf(C, p.r))
  : p.e ? p.e : p.rb ? T.blocked : p.s >= 400 ? T.reasons[p.s] ?? T.errorAnswer
  : p.x || !p.ct ? kindOf(p) : T.kindAndType(kindOf(p), p.ct);
const whyNot = (p) => T.why[p.why] ?? p.why ?? '';
const issuesText = (p) => SEV.filter((s) => p[SEV_KEY[s]]).map((s) => T.severity[s].count(p[SEV_KEY[s]])).join(', ');
const markOf = (p, lens) => (lens === 'issues'
  ? (p.err ? 'broken' : p.warn ? 'warn' : p.note ? 'note' : isPage(p) ? 'ok' : 'file')
  : p.cls === 'ok' ? (isPage(p) ? 'ok' : 'file') : p.cls);
const onlyLoaded = (p) => !!p.lo && !p.n;
const notForSearch = (p) => p.x || onlyLoaded(p) || (!isPage(p) && p.cls === 'ok');

const urlButton = (C, i, ctx = '') => `<button type="button" class="url" data-page="${i}" data-ctx="${ctx}" aria-label="${esc(C.pages[i].path)}">${brk(C.pages[i].path)}</button>`;
/** The detail of a finding: our words, the URLs it names (linked to their sheets) and words of the page. */
const detailHtml = (C, row) => (row[2] ?? []).map((part) =>
  typeof part === 'number' ? urlButton(C, part)
  : typeof part === 'string' ? esc(part)
  : Array.isArray(part) ? `<span class="u">${brk(shortOf(C, part[0]))}</span>`
  : said(C.pages[row[1]], part.q)).join('');

// ------------------------------------------------------------ what was already looked at
const TICKS = {};
const ticksOf = (key) => (TICKS[key] ??= new Set());

// ------------------------------------------------------------ comparisons
const diffCache = new Map();
/** What changed between a crawl and the one before it. */
function sinceOf(key) {
  if (!DATA.diffs[key]) return null;
  const id = `${key} ${LANG}`;
  if (!diffCache.has(id)) {
    const D = local(DATA.diffs[key]);
    const by = (rows) => { const out = new Map(); for (const row of rows) { const code = D.rules[row[0]]; if (!out.has(code)) out.set(code, []); out.get(code).push(row); } return out; };
    D.newBy = by(D.problems.new);
    D.solvedBy = by(D.problems.solved);
    D.from = keptOf(key)?.since;
    diffCache.set(id, D);
  }
  return diffCache.get(id);
}

// ------------------------------------------------------------ a crawl that did not get to the end
// The checks that need the whole site do not run when it was cut.
const WHOLE = new Set(['broken-resource', 'orphan-page', 'few-inlinks', 'only-nofollow-links', 'short-cache']);
/** The first `n` answers of a crawl, as if it had been stopped there. */
function stoppedAt(key, order, seconds) {
  const m = rawOf(key), kept = new Set(order), to = new Map(order.map((i, k) => [i, k]));
  const at = (x) => (typeof x === 'number' ? to.get(x) ?? m.pages[x].u : x);
  const pages = order.map((i) => {
    const p = { ...m.pages[i] };
    if (p.r != null) p.r = at(p.r);
    if (p.via != null) p.via = to.get(p.via);
    if (p.in) p.in = p.in.filter(([from]) => kept.has(from)).map(([from, ...rest]) => [to.get(from), ...rest]);
    if (p.lo) p.lo = { ...p.lo, eg: at(p.lo.eg), css: p.lo.css == null ? null : at(p.lo.css) };
    delete p.hl; delete p.hb;
    return p;
  });
  const detail = (parts) => parts.map((x) => (typeof x !== 'number' ? x : to.has(x) ? to.get(x) : [m.pages[x].u]));
  const issues = m.issues.filter(([r, p]) => !WHOLE.has(m.rules[r]) && (p < 0 || kept.has(p)))
    .map(([r, p, parts, ...rest]) => [r, p < 0 ? p : to.get(p), Array.isArray(parts) ? detail(parts) : { '§': parts['§'].map(detail) }, ...rest]);
  const summary = { ...m.summary, urls: pages.length, internal_urls: pages.filter((p) => !p.x).length, html_pages: pages.filter(isPage).length, indexable_pages: pages.filter((p) => isPage(p) && p.ix).length,
    redirects: pages.filter((p) => classOf(p) === 'redirect').length, client_errors: pages.filter((p) => p.s >= 400 && p.s < 500).length, server_errors: pages.filter((p) => p.s >= 500).length,
    failed_requests: pages.filter((p) => p.e && !p.s).length, blocked_by_robots: pages.filter((p) => p.rb).length, external_urls_checked: pages.filter((p) => p.x).length };
  for (const sev of SEV) summary[`${sev}s`] = issues.filter(([r]) => (DATA.rules[m.rules[r]][0]) === sev).length;
  return { ...m, pages, issues, summary, interrupted: true, truncated: false, duration: seconds, not_run: [...WHOLE], rules: m.rules };
}
