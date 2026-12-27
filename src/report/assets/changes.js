// The change report. Everything is drawn from one embedded object,
// #report-data, written by src/report/changes/html.rs (which describes its
// shape); nothing is fetched. The words are in TEXT, one file per language,
// and shared.js has what is the same as in the report of a crawl.
//
// Crawled text is always escaped: whatever goes into innerHTML passes through
// esc(), detailHtml() or brk(). So is what a crawl.json says of itself, such as
// the codes of its rules: anyone can have written it.
(() => {
'use strict';

// ------------------------------------------------------------ state
let R = null;
const LOST = ['broken', 'noindex', 'blocked', 'canonical', 'unreadable', 'refresh', 'notapage', 'gone'];
// The pages that only one of the crawls could tell about.
const FAR = ['away', 'outunknown', 'appeared', 'inunknown', 'besideFar'];
const ORDER = [...LOST.slice(0, -1), 'redirect', 'gone', 'back', 'added', 'changed', 'besideChanged', 'besideNew', 'besideGone', ...FAR];
const KIND_SIGN = { broken: 'broken', noindex: 'note', blocked: 'blocked', canonical: 'note', unreadable: 'broken', refresh: 'redirect', notapage: 'file', redirect: 'redirect', back: 'ok', added: 'ok' };
const FILTERS = {
  all: () => true,
  lost: (k) => LOST.includes(k) || k === 'redirect',
  back: (k) => k === 'back', added: (k) => k === 'added', changed: (k) => k === 'changed',
  beside: (k) => /^beside(New|Gone|Changed)$/.test(k),
  far: (k) => FAR.includes(k),
};
const T = { q: '', kind: 'all', field: '', sort: 'what', dir: 1, page: 0, rows: [] };
const FIRST = 4, STEP = 20;
const perPage = () => (matchMedia('(max-width: 38rem)').matches ? 20 : 50);

const short = (u) => (u.startsWith(R.origin + '/') ? u.slice(R.origin.length) : u === R.origin ? '/' : u.replace(/^https?:\/\//, ''));
/** A URL as it is shown. It does not wrap after the slash it starts with. */
const shown = (u) => brk(short(u)).replace(/^\/<wbr>/, '/');
/** A URL that opens its sheet. One that no crawl asked for has none. */
const urlButton = (i, ctx) => R.urls[i].o ? `<span class="u">${shown(R.urls[i].u)}</span>` : `<button type="button" class="url" data-url="${i}"${ctx ? ` data-ctx="${ctx}"` : ''} aria-label="${esc(short(R.urls[i].u))}">${shown(R.urls[i].u)}</button>`;

/** The detail of a finding: our words, the URLs it names (linked to their sheets) and words of the page. */
const detailHtml = (i, detail) => (detail ?? []).map((part) =>
  typeof part === 'number' ? urlButton(part)
  : typeof part === 'string' ? esc(part)
  : Array.isArray(part) ? `<span class="u">${shown(part[0])}</span>`
  : inLang((R.urls[i].now ?? R.urls[i].was)?.lang, esc(part.q))).join('');

function prepare(m) {
  const { origin, host } = new URL(m.seed);
  R = { ...m, origin, host };
  R.rules = m.rules.map(([code, sev, title, ...explain], i) => ({ i, code, sev, title, explain }));
  R.urls = m.urls.map((u, i) => ({ ...u, i, new: [], solved: [], left: [], unsure: [], still: [], lc: `${u.u} ${u.was?.t ?? ''} ${u.now?.t ?? ''}`.toLowerCase() }));
  // A finding is [rule, URL, detail] and, when it cannot be compared, why and in which crawl it is.
  R.found = { ...m.problems, unsure: m.problems.unsure.map(([row, why, side]) => [...row, why, side]) };
  for (const fate of ['new', 'solved', 'left', 'unsure']) for (const row of R.found[fate]) R.urls[row[1]][fate].push(row);
  for (const [, , rows] of R.found.still) for (const row of rows) R.urls[row[1]].still.push(row);
  R.lists = Object.fromEntries(m.steps.map((step) => [step.k, step.list]));
  R.lists.changed = m.changed;
  R.lists.beside = m.beside.filter((i) => !FAR.includes(R.urls[i].k));
  R.moved = R.urls.filter((u) => u.k);
  R.sevOf = (rows, sev) => rows.filter(([r]) => R.rules[r].sev === sev).length;
  R.stillOf = (sev) => R.found.still.reduce((n, [r, k]) => n + (R.rules[r].sev === sev ? k : 0), 0);
  // Two crawls of the same minute are told apart by their seconds.
  const seconds = when(m.was.started) === when(m.now.started);
  R.from = when(m.was.started, seconds);
  R.to = when(m.now.started, seconds);
}

// ------------------------------------------------------------ what a URL was and is
/** The state of a URL in one crawl: a sign and a few words. */
function stateOf(row, u) {
  const S = TEXT.state;
  if (!row) return ['', `<span class="nil">${u.un === 2 ? S.unchecked : u.un ? S.unreached : S.absent}</span>`];
  const code = row.s ? `${row.s} ${TEXT.reasons[row.s] ?? ''}`.trim() : '';
  if (row.rb) return ['blocked', S.robots];
  if (!row.s) return ['broken', `${S.noAnswer}${row.e ? `: ${esc(row.e)}` : ''}`];
  if (row.s >= 400) return ['broken', esc(code)];
  if (row.s >= 300 && !row.r) return ['redirect', esc(code)];
  if (row.r) return ['redirect', `${row.s} ${S.to} <span class="u">${shown(row.r)}</span>`];
  if (row.ix) return ['ok', `${code}, ${S.indexable}`];
  if (row.why === 'noindex') return ['note', `${code}, ${S.noindex}`];
  if (row.why === 'canonicalised') return ['note', `${code}, ${S.canonicalTo} <span class="u">${shown(row.c)}</span>`];
  if (row.why === 'unreadable answer') return ['broken', `${code}, ${S.unreadable}`];
  if (row.why === 'meta refresh') return ['redirect', `${code}, ${S.refresh}`];
  return ['file', code];
}
const stateHtml = (row, u) => { const [s, text] = stateOf(row, u); return (s ? sign(s) : '') + text; };
const canonicalHtml = (row) => (!row ? '' : row.c === 1 ? TEXT.state.ownCanonical : row.c ? `<span class="u">${shown(row.c)}</span>` : TEXT.state.noCanonical);

/** Two texts with the words that went and the ones that came. Unrelated texts are left as they are. */
function wordsApart(a, b) {
  if (a == null || b == null) return [a == null ? null : esc(a), b == null ? null : esc(b)];
  const cut = (s) => s.match(/\s+|[^\s]+/g) ?? [];
  const x = cut(a), y = cut(b), n = x.length, m = y.length;
  if (n * m > 40000) return [esc(a), esc(b)];
  const L = Array.from({ length: n + 1 }, () => new Uint16Array(m + 1));
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) L[i][j] = x[i] === y[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  const keepX = new Set(), keepY = new Set();
  for (let i = 0, j = 0; i < n && j < m;) {
    if (x[i] === y[j]) { keepX.add(i++); keepY.add(j++); } else if (L[i + 1][j] >= L[i][j + 1]) i++; else j++;
  }
  const same = x.filter((w, i) => keepX.has(i) && w.trim()).length;
  if (same < 0.3 * Math.min(x.filter((w) => w.trim()).length, y.filter((w) => w.trim()).length)) return [esc(a), esc(b)];
  const mark = (words, keep, tag) => {
    let out = '', open = false;
    words.forEach((w, i) => {
      // A space between two marked words belongs to the mark.
      const marked = w.trim() ? !keep.has(i) : open && i + 1 < words.length && !keep.has(i + 1);
      if (marked !== open) { out += marked ? `<${tag}>` : `</${tag}>`; open = marked; }
      out += esc(w);
    });
    return out + (open ? `</${tag}>` : '');
  };
  return [mark(x, keepX, 'del'), mark(y, keepY, 'ins')];
}

/** What changed of a URL, as [what, before, now] in HTML. */
function pairsOf(u) {
  const out = [], ch = u.ch ?? [];
  if (!u.was || !u.now || !ch.length || ch.includes('status') || ch.includes('redirect') || ch.includes('index')) out.push(['status', stateHtml(u.was, u), stateHtml(u.now, u)]);
  else if (ch.includes('canonical')) out.push(['canonical', canonicalHtml(u.was), canonicalHtml(u.now)]);
  for (const [field, key] of [['title', 't'], ['description', 'ds'], ['heading', 'h1']]) {
    if (!ch.includes(field)) continue;
    const [a, b] = wordsApart(u.was[key], u.now[key]);
    const text = (html, row) => (html == null ? `<span class="nil">${TEXT.state.none}</span>` : inLang(row.lang, html));
    out.push([field, text(a, u.was), text(b, u.now)]);
  }
  return out;
}
const pairHtml = ([what, was, now], named) =>
  `<dl class="pair">${named ? `<div class="what"><dt class="vh">${TEXT.pageHtml.fieldFilter}</dt><dd>${TEXT.what[what]}</dd></div>` : ''}`
  + `<div class="was"><dt>${TEXT.before}</dt><dd>${was}</dd></div><div class="now"><dt>${TEXT.now}</dt><dd>${now}</dd></div></dl>`;
const pairsHtml = (u) => { const pairs = pairsOf(u); return `<div class="pairs">${pairs.map((p) => pairHtml(p, pairs.length > 1 || p[0] !== 'status')).join('')}</div>`; };

// ------------------------------------------------------------ masthead
const sizeOf = (kind) => R.lists[kind]?.length ?? 0;
const titleOf = (kind) => R.steps.find((step) => step.k === kind).t;
const named = (list) => list.slice(0, 2).map((i) => short(R.urls[i].u)).join(', ') + (list.length > 2 ? '…' : '');
const VERDICT_SIGNS = { same: ['ok'], calm: ['ok'], better: ['ok'], mixed: ['broken', 'ok'], worse: ['broken'] };

function renderMast() {
  const F = R.found;
  document.title = TEXT.documentTitle(R.host);
  $('#m-host').textContent = $('#n-host').textContent = R.host;
  $('#m-dates').textContent = TEXT.fromTo(R.from, R.to);
  $('#f-version').textContent = R.version;
  $('#m-verdict').innerHTML = `<span class="signs">${VERDICT_SIGNS[R.verdict].map(sign).join('')}</span><span>${esc(R.says)}</span>`;
  $('#m-lede').textContent = R.facts;

  // The tally is the part of the problems.
  const cell = (n, s, column) => `<td class="${n ? '' : 'is-zero'}${column === 2 ? ' quiet' : ''}">${n ? `<a href="#${['new', 'solved', 'still'][column]}"><b>${num(n)}</b><span class="vh">${TEXT.scoreCell(n, s, column)}</span></a>` : `<b>0</b>`}</td>`;
  $('#m-score').innerHTML = `<caption class="vh">${TEXT.scoreCaption}</caption><thead><tr><td></td>${TEXT.scoreHeads.map((h) => `<th scope="col">${h}</th>`).join('')}</tr></thead><tbody>`
    + SEV.map((s) => `<tr><th scope="row">${sign(SEV_SIGN[s])}${TEXT.severity[s].title}</th>${cell(R.sevOf(F.new, s), s, 0)}${cell(R.sevOf(F.solved, s), s, 1)}${cell(R.stillOf(s), s, 2)}</tr>`).join('') + '</tbody>';

  // What to look at first: the pages that were lost, then the new errors that those do not explain.
  const first = [...LOST.filter((k) => k !== 'gone' && sizeOf(k)).map((k) => [KIND_SIGN[k], `#leg-${k}`, titleOf(k), named(R.lists[k])])];
  const told = new Set(LOST.flatMap((k) => R.lists[k] ?? []));
  const byRule = groups(F.new).filter(([r]) => R.rules[r].sev !== 'notice').map(([r, rows]) => [r, rows, rows.filter(([, i]) => !told.has(i)).length]).filter(([, , n]) => n);
  if (sizeOf('gone')) byRule.splice(byRule.filter(([r]) => R.rules[r].sev === 'error').length, 0, null);
  for (const g of byRule) {
    if (!g) first.push(['blocked', '#leg-gone', titleOf('gone'), named(R.lists.gone)]);
    else first.push([SEV_SIGN[R.rules[g[0]].sev], `#new-${g[0]}`, `${TEXT.urls(g[1].length)}: ${R.rules[g[0]].title}`, named(g[1].map(([, i]) => i))]);
  }
  const box = $('#m-first');
  box.hidden = !first.length;
  box.innerHTML = first.length ? `<h2>${TEXT.firstTitle}</h2><ol>${first.slice(0, 3).map(([s, to, title, where]) => `<li><a href="${to}">${sign(s)}<span><b>${titleHtml(title)}</b><small>${esc(where)}</small></span></a></li>`).join('')}</ol>` : '';
  renderFar();
}

/** The findings of a list by rule, in the order of the rules: [rule, rows]. */
function groups(rows) {
  const by = new Map();
  for (const row of rows) { if (!by.has(row[0])) by.set(row[0], []); by.get(row[0]).push(row); }
  return [...by].sort((a, b) => a[0] - b[0]);
}

/** In what the crawls themselves differ, and what this report does about it. */
function renderFar() {
  const box = $('#m-far');
  box.hidden = !R.differs.length;
  box.innerHTML = `<h2>${esc(R.apart)}</h2><ul>${R.differs.map((d) => `<li><b>${esc(d.what)}</b> ${esc(d.so)}</li>`).join('')}</ul>`;
}

// ------------------------------------------------------------ the road
// The drawings are 160 by 92; the road itself is a line of the box, at x = 60.
const at = (kind, x, y, size) => `<g transform="translate(${x} ${y}) scale(${size / 16})" class="sign s-${kind}">${SIGNS[kind]}</g>`;
const OUT = 'M60 4C60 34 72 46 100 46H110', IN = 'M22 20H30C52 20 60 34 60 60';
const DRAW = {
  start: '<circle class="tipp" cx="60" cy="27" r="13"/>',
  end: '<path class="tipp" d="M42 44H78L60 74Z"/><path class="way" d="M38 80H82" style="stroke-width:5"/>',
  exit: (kind) => `<path class="way" d="${OUT}"/><path class="tipp" d="M108 33 126 46 108 59Z"/>${at(kind, 131, 34, 24)}`,
  gone: `<path class="way" d="${OUT}"/><path class="way" d="M112 28V64"/>`,
  away: `<path class="way far" d="${OUT}H142"/>`,
  join: `<path class="way" d="${IN}"/>${at('ok', 2, 8, 24)}`,
  appeared: `<path class="way far" d="M4 20H30C52 20 60 34 60 60"/>`,
  changed: '<path class="post-l" d="M60 44H92"/><rect class="post" x="92" y="24" width="50" height="40"/><path class="post-l" d="M100 37H128M97 40 131 34M100 51H134"/>',
  same: '',
};
const drawing = (html) => `<svg viewBox="0 0 160 92" aria-hidden="true" focusable="false">${html}</svg>`;

function moves(list, id) {
  const more = list.length - FIRST;
  return `<ul class="moves" data-list="${id}">${list.slice(0, FIRST).map((i) => moveHtml(i, id)).join('')}</ul>${more > 0 ? `<div class="more" data-more-of="${id}">${moreHtml(list, FIRST)}</div>` : ''}`;
}
/** In a box of the road, only what the box does not say by itself: every page that leaves could be indexed before. */
function legPair(u, id) {
  const one = (label, html) => `<dl class="pair"><div class="now"><dt>${label}</dt><dd>${html}</dd></div></dl>`;
  if (id === 'back') return one(TEXT.before, stateHtml(u.was, u));
  if (['gone', 'away', 'added', 'appeared'].includes(id)) {
    const row = u.was ?? u.now;
    return one(TEXT.what.title, row.t ? inLang(row.lang, esc(row.t)) : `<span class="nil">${TEXT.state.none}</span>`);
  }
  return ['changed', 'beside', 'outunknown', 'inunknown'].includes(id) ? pairsHtml(u) : one(TEXT.now, stateHtml(u.now, u));
}
const moveHtml = (i, id) => `<li><div>${urlButton(i, `leg:${id}`)}</div>${legPair(R.urls[i], id)}</li>`;
const moreHtml = (list, shown) => {
  const left = list.length - shown;
  return left > 0 ? `<button type="button" class="btn" data-more>${TEXT.showMore(Math.min(STEP, left))}</button><button type="button" class="linkbtn" data-in-table>${TEXT.listInTable(list.length)}</button><span class="print-only">${TEXT.shownOf(shown, list.length)}</span>` : '';
};

function renderRoad() {
  const { counts, steps, changed } = R;
  $('#pages-lede').textContent = steps.length ? TEXT.roadLede : TEXT.roadLedeStill;
  let total = counts.start, k = 0;
  const legs = [];
  const leg = (id, count, under, draw, title, body, cls = '') => legs.push(
    `<li class="leg${cls}" id="leg-${id}" style="--k:${k++}"><div class="leg-n"><b>${count}</b><span>${under}</span></div><div class="leg-d">${drawing(draw)}</div><div class="leg-t"><h3>${title}</h3>${body}</div></li>`);
  const side = (s) => (s.cut ? TEXT.cutNote(s.limit) : '');
  leg('start', num(counts.start), TEXT.startCount(counts.start), DRAW.start, TEXT.startTitle(counts.start),
    `<p><span class="date">${R.from}.</span> ${TEXT.startText(R.was.urls, side(R.was))}</p>`, ' is-start');
  const joins = { back: DRAW.join, added: DRAW.join, appeared: DRAW.appeared, inunknown: DRAW.appeared };
  for (const { k: kind, t, why, list } of steps) {
    const dir = joins[kind] ? 1 : -1;
    total += dir * list.length;
    const draw = joins[kind] ?? (kind === 'gone' ? DRAW.gone : FAR.includes(kind) ? DRAW.away : DRAW.exit(KIND_SIGN[kind]));
    leg(kind, `${dir < 0 ? '−' : '+'}${num(list.length)}`, TEXT.total(total), draw, esc(t), `<p>${esc(why)}</p>${moves(list, kind)}`, FAR.includes(kind) ? ' is-far' : '');
  }
  if (changed.length) {
    const parts = Object.keys(TEXT.fields).map((key) => [key, changed.filter((i) => R.urls[i].ch.includes(key)).length]).filter(([, n]) => n).map(([key, n]) => TEXT.fields[key](n));
    leg('changed', num(changed.length), TEXT.stays(changed.length), DRAW.changed, TEXT.changedTitle(changed.length), `<p>${TEXT.changedParts(parts)}</p>${moves(changed, 'changed')}`);
  }
  if (counts.straight) leg('same', num(counts.straight), TEXT.stays(counts.straight), DRAW.same, TEXT.straightTitle(counts.straight), `<p>${TEXT.straightText}</p>`);
  leg('end', num(counts.end), TEXT.startCount(counts.end), DRAW.end, TEXT.endTitle(counts.end),
    `<p><span class="date">${R.to}.</span> ${TEXT.endText(R.now.urls, side(R.now))}</p>`, ' is-end');
  $('#road').innerHTML = legs.join('');
  $('#road').classList.add('is-fresh');
  const beside = R.lists.beside, far = R.beside.length - beside.length;
  $('#beside').innerHTML = R.beside.length
    ? `<h3>${TEXT.besideTitle(R.beside.length)}</h3><p>${beside.length ? TEXT.besideLede : TEXT.besideLedeFar}${far && beside.length ? ` ${TEXT.besideFar(far)}` : ''}</p>${beside.length ? moves(beside, 'beside') : ''}` : '';
}

// ------------------------------------------------------------ problems
/** What there is to know about the page of a finding, when it explains the finding. */
function tagOf(i, fate) {
  const kind = R.urls[i].k;
  const text = fate === 'new' ? (kind === 'added' || kind === 'besideNew' ? TEXT.tagNew : kind === 'back' ? TEXT.tagBack : '')
    : fate === 'left' ? (kind === 'gone' || kind === 'besideGone' ? TEXT.tagGone : TEXT.tagLost) : '';
  return text ? ` <span class="tag">${text}</span>` : '';
}
const ruleSummary = (r, count, where = '') => `<summary><span class="rule-title">${sign(SEV_SIGN[R.rules[r].sev])}${titleHtml(R.rules[r].title)}<span class="vh"> (${TEXT.severity[R.rules[r].sev].one})</span>${where ? `<small class="rule-where">${esc(where)}</small>` : ''}</span><span class="rule-count">${count}</span><code class="rule-code">${esc(R.rules[r].code)}</code></summary>`;
const ruleRow = ([r, rows], fate, id = '') => `<details class="rule"${id ? ` id="${id}"` : ''} data-rule="${r}" data-fate="${fate}">${ruleSummary(r, TEXT.urls(rows.length), fate === 'left' ? '' : named(rows.map(([, i]) => i)))}<div class="rule-body"></div></details>`;
const perSev = (rows) => TEXT.list(SEV.map((s) => [s, R.sevOf(rows, s)]).filter(([, n]) => n).map(([s, n]) => TEXT.sev(n, s)));

function renderProblems() {
  const F = R.found, still = F.still.reduce((n, [, k]) => n + k, 0);
  const was = F.solved.length + F.left.length + still + F.unsure.filter((r) => !r[4]).length;
  const now = F.new.length + still + F.unsure.filter((r) => r[4]).length;
  $('#problems-lede').textContent = was + now ? TEXT.problemsLede({
    was, now, still, new: F.new.length, solved: F.solved.length, left: F.left.length,
    unsureWas: F.unsure.filter((r) => !r[4]).length, unsureNow: F.unsure.filter((r) => r[4]).length,
  }) : TEXT.noProblems;
  const out = [];
  const head = (title, text) => `<div class="fate-head"><h3>${title}</h3>${text ? `<p>${text}</p>` : ''}</div>`;
  out.push(`<div class="fate" id="new">${head(TEXT.fate.new.title, F.new.length ? `${perSev(F.new)}.` : TEXT.fate.new.none)}${groups(F.new).map((g) => ruleRow(g, 'new', `new-${g[0]}`)).join('')}</div>`);
  const fold = (id, title, text, inside) => `<details class="rule fold" id="${id}"><summary><span class="rule-title">${title}</span></summary><div class="fold-in"><p>${text}</p>${inside}</div></details>`;
  out.push(`<div class="fate" id="solved">${head(TEXT.fate.solved.title, F.solved.length ? `${perSev(F.solved)}.` : TEXT.fate.solved.none)}${groups(F.solved).map((g) => ruleRow(g, 'solved')).join('')}</div>`);
  if (F.unsure.length) {
    out.push(`<div class="fate is-far" id="unsure">${head(TEXT.fate.unsure.title, `${perSev(F.unsure)}. ${TEXT.fate.unsure.text}`)}${R.doubts.map(({ t, why }, k) =>
      `<div class="why-far"><h4>${esc(t)}</h4><p>${esc(why)}</p></div>${groups(F.unsure.filter((r) => r[3] === k)).map((g) => ruleRow(g, `unsure-${k}`)).join('')}`).join('')}</div>`);
  }
  const folds = [];
  if (F.left.length) folds.push(fold('left', TEXT.fate.left.title(perSev(F.left)), TEXT.fate.left.text, groups(F.left).map((g) => ruleRow(g, 'left')).join('')));
  if (still) folds.push(fold('still', TEXT.fate.still.title(TEXT.list(SEV.filter(R.stillOf).map((s) => TEXT.sev(R.stillOf(s), s)))), TEXT.fate.still.text,
    F.still.map(([r, n]) => `<details class="rule" data-rule="${r}" data-fate="still">${ruleSummary(r, TEXT.urls(n))}<div class="rule-body"></div></details>`).join('')));
  if (folds.length) out.push(`<div class="fate">${folds.join('')}</div>`);
  $('#problems-body').innerHTML = out.join('');
}

function rowsOf(det) {
  const r = +det.dataset.rule, fate = det.dataset.fate;
  if (fate === 'still') return R.found.still.find(([k]) => k === r)[2];
  const [name, why] = fate.split('-');
  return R.found[name].filter((row) => row[0] === r && (!why || row[3] === +why));
}
/** The detail and, when only one crawl has it, which one. */
const detailOf = ([, i, detail, , side]) => [detailHtml(i, detail), side == null ? '' : TEXT.side[side]].filter(Boolean).join('; ');
function fillRule(det) {
  const body = det.dataset.rule && $('.rule-body', det);
  if (!body || body.childElementCount) return;
  const r = R.rules[+det.dataset.rule], fate = det.dataset.fate, rows = rowsOf(det);
  const [what, why, fix] = r.explain;
  const total = fate === 'still' ? R.found.still.find(([k]) => k === r.i)[1] : rows.length;
  const full = fate === 'new' || fate.startsWith('unsure');
  body.innerHTML = (what && full ? `<dl class="explain"><div><dt>${TEXT.meaning}</dt><dd>${rich(what)}</dd></div><div><dt>${TEXT.whyItMatters}</dt><dd>${rich(why)}</dd></div><div><dt>${TEXT.howToFix}</dt><dd>${rich(fix)}</dd></div></dl>`
    : what && fate === 'solved' ? `<dl class="explain"><div><dt>${TEXT.whatItMeant}</dt><dd>${rich(what)}</dd></div></dl>` : '')
    + (full ? `<div class="actions"><button type="button" class="btn" data-copy>${TEXT.copyUrls(rows.length)}</button></div>` : '')
    + `<ul class="finds"></ul><div class="more"></div>`;
  det.dataset.total = total;
  addFinds(det, 10);
}
function addFinds(det, n) {
  const ul = $('.finds', det), have = ul.childElementCount, rows = rowsOf(det), fate = det.dataset.fate;
  ul.insertAdjacentHTML('beforeend', rows.slice(have, have + n).map((row) =>
    `<li><span>${urlButton(row[1], `rule:${det.dataset.rule}:${fate}`)}${tagOf(row[1], fate)}</span><span class="detail">${detailOf(row)}</span></li>`).join(''));
  const now = ul.childElementCount, left = rows.length - now, total = +det.dataset.total;
  $('.more', det).innerHTML = left > 0 ? `<button type="button" class="btn" data-more-finds>${TEXT.showMore(Math.min(100, left))}</button><span>${TEXT.shownOf(now, total)}</span>`
    : total > now ? `<span>${TEXT.shownOf(now, total)}</span>` : '';
}

// ------------------------------------------------------------ every change
function renderTableTools() {
  const n = R.moved.length;
  $('#changes-lede').textContent = n ? TEXT.changesLede(n, R.counts.same) : TEXT.noChanges(R.counts.compared);
  $('#changes-body').hidden = !n;
  if (!n) return;
  $('#t-kind').innerHTML = Object.keys(FILTERS).map((key) => {
    const k = R.moved.filter((u) => FILTERS[key](u.k)).length;
    return k ? `<button type="button" class="chip" data-kind="${key}"><span>${TEXT.kinds[key]}</span><b>${num(k)}</b></button>` : '';
  }).join('');
  const fields = Object.keys(TEXT.fieldNames).filter((f) => R.moved.some((u) => u.ch?.includes(f)));
  $('#t-field').innerHTML = `<option value="">${TEXT.anyField}</option>` + fields.map((f) => `<option value="${f}">${TEXT.fieldNames[f][0].toUpperCase()}${TEXT.fieldNames[f].slice(1)}</option>`).join('');
  $('#t-head').innerHTML = ['url', 'what', 'pair', 'found'].map((c) => `<th scope="col" class="col-${c}">${c === 'pair' ? `<span class="head">${TEXT.columns.pair}</span>` : `<button type="button" data-sort="${c}" aria-description="${TEXT.sortable}">${TEXT.columns[c]}</button>`}</th>`).join('');
}
function renderTable() {
  if (!R.moved.length) return;
  const q = T.q.trim().toLowerCase(), order = new Map(ORDER.map((k, i) => [k, i]));
  const val = { url: () => 0, what: (u) => order.get(u.k), found: (u) => u.new.length }[T.sort];
  T.rows = R.moved.filter((u) => FILTERS[T.kind](u.k) && (!T.field || u.ch?.includes(T.field)) && (!q || u.lc.includes(q)))
    .sort((a, b) => T.dir * (val(a) - val(b)) || (T.sort === 'url' ? T.dir : 1) * (a.u < b.u ? -1 : 1));
  const n = T.rows.length, per = perPage(), last = Math.max(1, Math.ceil(n / per));
  T.page = Math.max(0, Math.min(T.page, last - 1));
  const from = T.page * per, shown = T.rows.slice(from, from + per);
  $('#t-body').innerHTML = shown.map((u) => {
    const [first, ...rest] = pairsOf(u), s = KIND_SIGN[u.k];
    return `<tr data-row="${u.i}"><td class="col-url">${urlButton(u.i, 'table')}</td><td class="col-what"><span class="what-l">${s ? sign(s) : '<span></span>'}<span>${TEXT.change[u.k]}</span></span></td>`
      + `<td class="col-pair">${first ? pairHtml(first, first[0] !== 'status') : ''}${rest.length ? `<p class="also">${TEXT.alsoChanged(rest.map(([w]) => TEXT.fieldNames[w]))}</p>` : ''}</td>`
      + `<td class="col-found">${u.new.length ? `<span>${TEXT.plusNew(u.new.length)}</span>` : ''}${u.solved.length ? `<span>${TEXT.minusSolved(u.solved.length)}</span>` : ''}</td></tr>`;
  }).join('');
  $('#t-table').hidden = !n;
  $('#t-empty').hidden = !!n;
  $('#t-status').textContent = n ? TEXT.tableStatus(n, R.moved.length, n > per ? from + 1 : 0, from + shown.length, TEXT.orders[T.sort][T.dir > 0 ? 0 : 1]) : '';
  $('.pager').hidden = last < 2;
  $('#t-prev').disabled = !T.page;
  $('#t-next').disabled = T.page >= last - 1;
  $('#t-page').textContent = TEXT.pageOf(T.page + 1, last);
  $('#t-q').value = T.q; $('#t-field').value = T.field;
  for (const chip of $('#t-kind').children) chip.setAttribute('aria-pressed', chip.dataset.kind === T.kind);
  for (const th of $('#t-head').children) {
    if (th.firstElementChild.dataset.sort === T.sort) th.setAttribute('aria-sort', T.dir > 0 ? 'ascending' : 'descending'); else th.removeAttribute('aria-sort');
  }
}

// ------------------------------------------------------------ about
function renderAbout() {
  const W = TEXT.twin, a = R.was, b = R.now;
  const differs = new Set(R.differs.map((d) => d.k));
  const row = (key, label, x, y) => `<tr${differs.has(key) ? ' class="is-diff"' : ''}><th scope="row">${label}${differs.has(key) ? ` <span class="tag">${W.different}</span>` : ''}</th><td>${x}</td><td>${y}</td></tr>`;
  const found = (s) => TEXT.list(SEV.map((sev, i) => TEXT.sev(s.found[i], sev)));
  $('#two').innerHTML = `<table class="twin"><caption class="vh">${TEXT.pageHtml.aboutTitle}</caption><colgroup><col><col><col></colgroup><thead><tr><td></td><th scope="col">${W.first}</th><th scope="col">${W.second}</th></tr></thead><tbody>`
    + row('order', W.started, R.from, R.to) + row('', W.took, TEXT.duration(a.duration), TEXT.duration(b.duration))
    + row('end', W.end, a.cut ? W.cut(a.limit) : W.yes, b.cut ? W.cut(b.limit) : W.yes)
    + row('checks', W.checks, num(a.checks), num(b.checks))
    + R.differs.filter((d) => d.row).map((d) => row('own', ...d.row.map(brk))).join('')
    + row('version', esc(R.tool), esc(a.version), esc(b.version)) + row('', W.urls, num(a.urls), num(b.urls)) + row('', W.pages, num(a.pages), num(b.pages))
    + row('', W.indexable, num(R.counts.start), num(R.counts.end)) + row('sitemap', W.sitemap, num(a.sitemap), num(b.sitemap)) + row('', W.found, found(a), found(b)) + '</tbody></table>';
  $('#about-body').innerHTML = `<div><h3>${TEXT.aboutRead}</h3><ul>${TEXT.notes.map((n) => `<li>${n}</li>`).join('')}</ul></div>`
    + `<div><h3>${TEXT.aboutAgain}</h3><p>${TEXT.againDiff}</p><pre><code>${esc(R.again)}</code></pre><p>${TEXT.againCrawl}</p><pre><code>${esc(b.command)}</code></pre><p>${TEXT.againKeep}</p></div>`;
}

// ------------------------------------------------------------ the sheet of one URL
let sheet = null;
function openSheet(i, ctx) {
  let list = ctx === 'table' ? T.rows.map((u) => u.i) : ctx?.startsWith('leg:') ? R.lists[ctx.slice(4)]
    : ctx?.startsWith('rule:') ? rowsOf({ dataset: { rule: ctx.split(':')[1], fate: ctx.split(':')[2] } }).map(([, k]) => k) : [i];
  if (!list.includes(i)) list = [i];
  sheet = { list, pos: list.indexOf(i) };
  if (!$('#sheet').open) $('#sheet').showModal();
  drawSheet();
}
function drawSheet() {
  const { list, pos } = sheet, u = R.urls[list[pos]], W = TEXT.sheet, { was, now } = u;
  $('#sheet-status').innerHTML = u.k ? `${KIND_SIGN[u.k] ? sign(KIND_SIGN[u.k]) : ''}<b>${TEXT.change[u.k]}</b>` : `<b>${W.nothing}</b>`;
  $('#sheet-h').innerHTML = brk(u.u);
  $('#sheet-h').setAttribute('aria-label', u.u);
  if (/^https?:\/\//i.test(u.u)) $('#sheet-open').href = u.u; else $('#sheet-open').removeAttribute('href');
  const [t, ds, h1] = [['t', 'title'], ['ds', 'description'], ['h1', 'heading']].map(([key, f]) => {
    const [a, b] = u.ch?.includes(f) ? wordsApart(was[key], now[key]) : [was?.[key] == null ? null : esc(was[key]), now?.[key] == null ? null : esc(now[key])];
    return [a, b].map((html, k) => { const row = k ? now : was; return html != null ? inLang(row.lang, html) : row?.pg ? `<span class="nil">${TEXT.state.none}</span>` : ''; });
  });
  const yes = (r) => (r ? (r.sm ? W.yes : W.no) : ''), page = was?.pg || now?.pg;
  const facts = [
    ['state', stateHtml(was, u), stateHtml(now, u), !was || !now || ['status', 'redirect', 'index'].some((f) => u.ch?.includes(f))],
    page && ['canonical', was?.pg ? canonicalHtml(was) : '', now?.pg ? canonicalHtml(now) : '', u.ch?.includes('canonical')],
    page && ['title', ...t, u.ch?.includes('title')], page && ['description', ...ds, u.ch?.includes('description')], page && ['heading', ...h1, u.ch?.includes('heading')],
    !u.x && ['sitemap', yes(was), yes(now)],
    ['linked', was ? TEXT.pages(was.n ?? 0) : '', now ? TEXT.pages(now.n ?? 0) : ''],
    !u.x && ['clicks', was?.d ?? '', now?.d ?? ''],
    page && ['words', was?.w == null ? '' : num(was.w), now?.w == null ? '' : num(now.w)],
    ['time', was?.ms == null ? '' : TEXT.ms(was.ms), now?.ms == null ? '' : TEXT.ms(now.ms)],
  ].filter(Boolean);
  const twin = (rows) => `<table class="twin"><colgroup><col><col><col></colgroup><thead><tr><td><span class="vh">${W.fact}</span></td><th scope="col">${TEXT.before}</th><th scope="col">${TEXT.now}</th></tr></thead><tbody>${rows.map(([key, a, b]) => `<tr><th scope="row">${W.facts[key]}</th><td>${a}</td><td>${b}</td></tr>`).join('')}</tbody></table>`;
  const diff = facts.filter((f) => f[3]), rest = facts.filter((f) => !f[3]);
  const found = (rows, title, fix) => (rows.length ? `<h2>${title}</h2><ul class="sheet-issues">${rows.map((row) => [row[0], detailOf(row)]).map(([r, detail]) => `<li>${sign(SEV_SIGN[R.rules[r].sev])}<div><p><b>${titleHtml(R.rules[r].title)}</b><span class="vh"> (${TEXT.severity[R.rules[r].sev].one})</span></p>${detail ? `<p class="detail">${detail}</p>` : ''}${fix && R.rules[r].explain[2] ? `<p>${rich(R.rules[r].explain[2])}</p>` : ''}</div></li>`).join('')}</ul>` : '');
  $('#sheet-body').innerHTML = (diff.length ? `<h2>${W.changed}</h2>${twin(diff)}` : '')
    + found(u.new, W.newP(u.new.length), true) + found(u.solved, W.solvedP(u.solved.length)) + found(u.left, W.leftP(u.left.length)) + found(u.unsure, W.unsureP(u.unsure.length)) + found(u.still, W.stillP(u.still.length))
    + `<h2>${diff.length ? W.all : W.nothing}</h2>${twin(rest)}`;
  $('#sheet-body').scrollTop = 0;
  $('#sheet-prev').disabled = !pos;
  $('#sheet-next').disabled = pos >= list.length - 1;
  $('.sheet-foot').hidden = list.length < 2;
  $('#sheet-pos').textContent = list.length > 1 ? W.position(pos + 1, list.length) : '';
}

// ------------------------------------------------------------ behaviour
function showInTable(over) {
  Object.assign(T, { q: '', kind: 'all', field: '', sort: 'what', dir: 1, page: 0 }, over);
  renderTable();
  $('#changes').scrollIntoView({ block: 'start' });
  $('#t-kind [aria-pressed="true"]').focus({ preventScroll: true });
}
function onClick(e) {
  const link = e.target.closest('a[href^="#"]');
  if (link) {
    // A link to something folded unfolds it, and the focus goes with it.
    const to = document.getElementById(link.hash.slice(1));
    if (to?.matches('details')) { to.open = true; fillRule(to); setTimeout(() => to.querySelector('summary').focus({ preventScroll: true })); }
    return;
  }
  const t = e.target.closest('button');
  if (!t) { const row = e.target.closest('#t-body tr'); if (row && getSelection().isCollapsed) openSheet(+row.dataset.row, 'table'); return; }
  const d = t.dataset;
  if (d.url != null) return openSheet(+d.url, d.ctx);
  const more = t.closest('[data-more-of]');
  if (more) {
    const id = more.dataset.moreOf, list = R.lists[id];
    if ('inTable' in d) return showInTable({ kind: LOST.includes(id) || id === 'redirect' ? 'lost' : FAR.includes(id) ? 'far' : id });
    const ul = more.previousElementSibling, have = ul.childElementCount;
    growMoves(more, have + STEP);
    return ul.children[have].querySelector('button').focus();
  }
  const det = t.closest('details[data-rule]');
  if ('moreFinds' in d) { const have = $('.finds', det).childElementCount; addFinds(det, 100); return $('.finds', det).children[have].querySelector('button')?.focus(); }
  if ('copy' in d) { const list = [...new Set(rowsOf(det).map(([, i]) => R.urls[i].u))]; return copy(list.join('\n'), t, TEXT.copied(list.length)); }
  if (d.kind) { T.kind = d.kind; T.page = 0; return renderTable(); }
  if (d.sort) { T.dir = T.sort === d.sort ? -T.dir : d.sort === 'found' ? -1 : 1; T.sort = d.sort; T.page = 0; return renderTable(); }
  if (t.id === 't-prev' || t.id === 't-next') { T.page += t.id === 't-next' ? 1 : -1; renderTable(); return $('#t-status').scrollIntoView({ block: 'start' }); }
  if (t.id === 't-clear') { Object.assign(T, { q: '', kind: 'all', field: '', page: 0 }); renderTable(); return $('#t-q').focus(); }
  if (t.id === 'sheet-close') return $('#sheet').close();
  if (t.id === 'sheet-prev' || t.id === 'sheet-next') {
    sheet.pos += t.id === 'sheet-next' ? 1 : -1;
    drawSheet();
    say(short(R.urls[sheet.list[sheet.pos]].u));
    if (t.disabled) $(t.id === 'sheet-next' ? '#sheet-prev' : '#sheet-next').focus();
    return;
  }
  if (t.id === 'sheet-copy') return copy(R.urls[sheet.list[sheet.pos]].u, t, TEXT.copied(1));
}
function growMoves(more, upTo) {
  const id = more.dataset.moreOf, list = R.lists[id], ul = more.previousElementSibling, have = ul.childElementCount;
  ul.insertAdjacentHTML('beforeend', list.slice(have, Math.max(have, upTo)).map((i) => moveHtml(i, id)).join(''));
  more.innerHTML = moreHtml(list, ul.childElementCount);
}
function bind() {
  for (const el of document.querySelectorAll('[data-t]')) el.innerHTML = TEXT.pageHtml[el.dataset.t].replace('{tool}', R.tool);
  for (const el of document.querySelectorAll('[data-t-hint]')) el.placeholder = TEXT.pageLabels[el.dataset.tHint];
  bindCommon();
  document.addEventListener('click', onClick);
  $('#problems-body').addEventListener('toggle', (e) => { if (e.target.open && e.target.dataset.rule) fillRule(e.target); }, true);
  $('#t-q').addEventListener('input', (e) => { T.q = e.target.value; T.page = 0; renderTable(); });
  $('#t-field').addEventListener('change', (e) => { T.field = e.target.value; T.page = 0; renderTable(); });
  new ResizeObserver(fitHost).observe($('.mast .wrap'));
  document.fonts.addEventListener('loadingdone', fitHost);
  // On paper what is new and what is solved is open and the rest keeps its titles.
  // The lists of the road grow, because the table is not printed.
  addEventListener('beforeprint', () => {
    for (const more of document.querySelectorAll('.road [data-more-of]')) growMoves(more, 24);
    for (const det of document.querySelectorAll('#problems-body details')) { det.dataset.open = det.open ? '1' : ''; det.open = /^(new|solved)$/.test(det.dataset.fate); fillRule(det); }
  });
  addEventListener('afterprint', () => { for (const det of document.querySelectorAll('#problems-body details')) det.open = det.dataset.open === '1'; });
}
prepare(JSON.parse($('#report-data').textContent));
bind();
renderMast();
fitHost();
renderRoad();
renderProblems();
renderTableTools();
renderTable();
renderAbout();
})();
