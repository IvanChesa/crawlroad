// ------------------------------------------------------------ all the URLs
// Only the rows on screen exist: with 10,000 URLs there are some thirty in the page.
const F = { q: '', resp: 'all', issue: 'any', kind: 'all', sort: 'issues', dir: -1, at: 0, rows: [], C: null, ruleSet: null, seenN: 0, ms: 0 };
const byText = (a, b) => (a < b ? -1 : a > b ? 1 : 0), byNumber = (a, b) => a - b;
/** The place of every URL when a crawl is sorted by a column. It is worked out once, so sorting again only compares numbers. */
const ranks = new WeakMap();
function rankOf(C, col) {
  const pages = C.pages, at = `${col.key} ${LANG} ${pages.length}`;
  if (!ranks.has(pages)) ranks.set(pages, new Map());
  const known = ranks.get(pages);
  if (!known.has(at)) {
    const list = pages.map((p) => [col.val(p), p.i]).sort((a, b) => ((a[0] == null || b[0] == null) ? (a[0] == null) - (b[0] == null) : col.cmp(a[0], b[0]))), rank = new Float64Array(pages.length);
    let r = 0;
    list.forEach(([v, i], k) => { if (k && (v == null ? list[k - 1][0] != null : list[k - 1][0] == null || col.cmp(list[k - 1][0], v) !== 0)) r++; rank[i] = v == null ? Infinity : r; });
    known.set(at, rank);
  }
  return known.get(at);
}
let collator = new Intl.Collator('en', { numeric: true, sensitivity: 'base' });
const linksIn = (p) => (onlyLoaded(p) ? null : p.n ?? 0);
const COLS = [
  { key: 'url', w: 'minmax(16rem, 2.4fr)', fixed: true, val: (p) => p.u, cmp: byText },
  { key: 'status', w: '7.5rem', on: 1, val: (p) => p.s, cmp: byNumber },
  { key: 'issues', w: '8.5rem', on: 1, first: -1, val: (p) => p.w8, cmp: byNumber },
  { key: 'title', w: 'minmax(14rem, 2fr)', on: 1, room: 58, val: (p) => p.h?.t, cmp: (a, b) => collator.compare(a, b) },
  { key: 'index', w: '10rem', on: 1, room: 70, val: (p) => (notForSearch(p) ? null : p.ix ? 0 : 1), cmp: byNumber },
  { key: 'depth', w: '5.5rem', num: true, on: 1, room: 44, val: (p) => p.d, cmp: byNumber },
  { key: 'inl', w: '6.5rem', num: true, on: 1, room: 78, first: -1, val: linksIn, cmp: byNumber },
  { key: 'ms', w: '5.5rem', num: true, on: 1, room: 84, first: -1, val: (p) => p.ms, cmp: byNumber },
  { key: 'size', w: '6rem', num: true, first: -1, val: (p) => p.b, cmp: byNumber, label: ['Size', 'Tamaño'], asc: ['smallest first', 'las más pequeñas primero'], desc: ['largest first', 'las más grandes primero'] },
  { key: 'words', w: '6rem', num: true, val: (p) => p.h?.w, cmp: byNumber, label: ['Words', 'Palabras'], asc: ['fewest first', 'de menos a más'], desc: ['most first', 'de más a menos'] },
  { key: 'score', w: '6.5rem', num: true, first: -1, val: (p) => p.ls, cmp: byNumber, label: ['Link score', 'Valor'], asc: ['lowest first', 'de menos a más'], desc: ['highest first', 'de más a menos'] },
  { key: 'desc', w: 'minmax(14rem, 2fr)', val: (p) => p.h?.ds, cmp: (a, b) => collator.compare(a, b), label: ['Description', 'Descripción'], asc: ['A to Z', 'de la A a la Z'], desc: ['Z to A', 'de la Z a la A'] },
  { key: 'type', w: '9rem', val: (p) => p.ct, cmp: byText, label: ['Type', 'Tipo'], asc: ['A to Z', 'de la A a la Z'], desc: ['Z to A', 'de la Z a la A'] },
];
const colWords = (c) => (c.label ? { label: _(...c.label), asc: _(...c.asc), desc: _(...c.desc) } : T.columns[c.key]);
let picked = null; // the columns chosen by hand; until then, the ones that fit

function tableDesk(C) {
  const opt = (v, label, now) => `<option value="${v}"${v === now ? ' selected' : ''}>${esc(label)}</option>`;
  return `<div class="desk-in is-table"><header class="table-head"><h1 tabindex="-1">${T.pageHtml.urlsTitle}</h1>${C.m.synthetic ? `<p class="flag">${_('Made-up data', 'Datos inventados')}</p>` : ''}</header>
    <div class="filters" role="search" aria-label="${_('Filters of the table', 'Filtros de la tabla')}">
      <label class="field grow"><span>${T.pageHtml.search}</span><input type="search" id="q" value="${esc(F.q)}" placeholder="${T.pageLabels.searchHint}" autocomplete="off" spellcheck="false"></label>
      ${C.live ? '' : `<label class="field"><span>${T.pageHtml.issues}</span><select id="f-issue">${['any', 'err', 'warn', 'note', 'none'].map((v) => opt(v, T.issueFilter[v], F.issue)).join('')}<optgroup label="${T.issueFilter.oneCheck}">${C.found.filter((r) => r.pages.length).map((r) => opt(`r:${r.code}`, `${r.title} (${num(new Set(r.pages).size)})`, F.issue)).join('')}</optgroup></select></label>`}
      <label class="field"><span>${T.pageHtml.kinds}</span><select id="f-kind">${['all', 'page', 'file', ...(C.pages.some((p) => p.x) ? ['ext'] : [])].map((v) => opt(v, T.kindFilter[v], F.kind)).join('')}</select></label>
      <details class="cols" id="cols"><summary class="btn">${_('Columns', 'Columnas')}${icon('down')}</summary><fieldset><legend class="vh">${_('Columns on screen', 'Columnas a la vista')}</legend>${COLS.filter((c) => !c.fixed).map((c) => `<label class="tickbox"><input type="checkbox" data-col="${c.key}"><span>${colWords(c).label}</span></label>`).join('')}</fieldset></details>
    </div>
    <ul class="chips" id="f-resp" aria-label="${T.pageHtml.answers}"></ul>
    <p class="t-status"><span id="t-status" role="status"></span> <button type="button" class="linkbtn" id="t-news" hidden></button> <button type="button" class="linkbtn" id="t-clear" hidden>${T.pageHtml.clear}</button> <button type="button" class="linkbtn" id="t-save" data-mock="${_('a CSV file with these rows and columns would be saved', 'se guardaría un CSV con estas filas y columnas')}">${_('Save this list as CSV', 'Guardar esta lista en CSV')}</button> ${notYet()}</p>
    <div class="grid" id="grid" role="grid" tabindex="0" aria-label="${T.pageHtml.urlsTitle}" aria-describedby="grid-help"><div class="g-head" role="rowgroup"><div class="g-row" role="row" id="g-head" aria-rowindex="1"></div></div><div class="g-body" id="g-body" role="rowgroup"></div></div>
    <p class="vh" id="grid-help">${_('Up and down arrows move between rows. Enter opens the sheet of the URL.', 'Las flechas arriba y abajo cambian de fila. Intro abre la ficha de la URL.')}</p></div>`;
}
const G = { cols: [], h: 40, compact: false, from: -1, to: -1 };
let gridWatch = null;
function tableReady(C) {
  if (F.C !== C) { if (F.C?.m.seed !== C.m.seed || C.live) resetFilters(); F.C = C; }
  if (F.issue.startsWith('r:')) { const r = C.rules.find((x) => x.code === F.issue.slice(2)); if (r?.rows.length) F.ruleSet = new Set(r.pages); else F.issue = 'any'; }
  collator = new Intl.Collator(LANG, { numeric: true, sensitivity: 'base' });
  if (C.live && F.sort === 'issues') Object.assign(F, { sort: 'arrival', dir: 1 });
  if (!C.live && F.sort === 'arrival') Object.assign(F, { sort: 'issues', dir: -1 });
  const grid = $('#grid');
  gridWatch?.disconnect();
  gridWatch = new ResizeObserver(() => fitColumns());
  gridWatch.observe(grid);
  grid.addEventListener('scroll', () => drawRows(), { passive: true });
  fitColumns(true);
  query();
}
function resetFilters(over = {}) { Object.assign(F, { q: '', resp: 'all', issue: 'any', kind: 'all', at: 0, ruleSet: null }, over); }

function fitColumns(force) {
  const grid = $('#grid');
  if (!grid) return;
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize), w = grid.clientWidth / rem, compact = w < 40;
  const cols = compact ? COLS.filter((c) => ['url', 'status', 'issues'].includes(c.key)) : COLS.filter((c) => c.fixed || (picked ? picked.has(c.key) : c.on && w >= (c.room ?? 0)));
  const live = F.C?.live ? cols.filter((c) => !['issues', 'inl'].includes(c.key)) : cols;
  if (!force && live.map((c) => c.key).join() === G.cols.map((c) => c.key).join() && compact === G.compact) return drawRows(true);
  G.cols = live; G.compact = compact; G.h = Math.round((compact ? 4.1 : 2.5) * rem);
  grid.classList.toggle('is-compact', compact);
  grid.style.setProperty('--cols', compact ? `minmax(0, 1fr) 6rem${F.C?.live ? "" : " 5.8rem"}` : live.map((c) => c.w).join(' '));
  grid.style.setProperty('--least', compact ? '0px' : `${live.reduce((n, c) => n + parseFloat(c.w.replace('minmax(', '')), 0) + 4.5}rem`);
  grid.style.setProperty('--row', `${G.h}px`);
  grid.setAttribute('aria-colcount', live.length);
  for (const input of $$('[data-col]')) { input.checked = live.some((c) => c.key === input.dataset.col); input.disabled = compact; }
  drawHead();
  drawRows(true);
}
function drawHead() {
  const focused = document.activeElement?.dataset?.sort;
  $('#g-head').innerHTML = G.cols.map((c) => { const on = F.sort === c.key; return `<div role="columnheader" class="g-${c.key}${c.num ? ' num' : ''}"${on ? ` aria-sort="${F.dir > 0 ? 'ascending' : 'descending'}"` : ''}><button type="button" data-sort="${c.key}">${colWords(c).label}</button></div>`; }).join('');
  if (focused) $(`[data-sort="${focused}"]`)?.focus();
}

/** Filter and sort. It takes a few milliseconds with 10,000 URLs, so it runs with every key. */
function query({ stay } = {}) {
  const { C } = F, began = performance.now(), q = F.q.trim().toLowerCase();
  const kind = { page: isPage, file: (p) => !p.x && !isPage(p) && p.cls === 'ok', ext: (p) => !!p.x }[F.kind];
  const issue = { err: (p) => p.err > 0, warn: (p) => p.warn > 0, note: (p) => p.note > 0, none: (p) => !p.w8 }[F.issue] ?? (F.issue === 'any' ? null : (p) => F.ruleSet.has(p.i));
  const base = (C.live ? JOB.order.map((i) => C.pages[i]) : C.pages).filter((p) => (!kind || kind(p)) && (!issue || issue(p)) && (!q || p.lc.includes(q)));
  F.rows = F.resp === 'all' ? base : base.filter((p) => p.cls === F.resp);
  const col = COLS.find((c) => c.key === F.sort);
  if (col) {
    F.rows = [...F.rows];
    const { dir } = F, urlRank = rankOf(C, COLS[0]), rank = C.live ? null : rankOf(C, col), { val, cmp } = col;
    // While it runs the values still change, so they are compared as they are.
    const by = rank ? (a, b) => { const x = rank[a.i], y = rank[b.i]; return x === y ? 0 : x === Infinity ? 1 : y === Infinity ? -1 : dir * (x - y); } : (a, b) => { const x = val(a), y = val(b); return x == null || y == null ? (x == null) - (y == null) : dir * cmp(x, y); };
    F.rows.sort((a, b) => by(a, b) || urlRank[a.i] - urlRank[b.i]);
  }
  F.ms = performance.now() - began;
  F.seenN = C.live ? JOB.n : 0;
  if (!stay) { F.at = 0; $('#grid').scrollTop = 0; }
  F.at = Math.min(F.at, Math.max(0, F.rows.length - 1));
  const total = C.live ? JOB.n : C.pages.length, words = col && colWords(col);
  $('#t-status').textContent = !F.rows.length ? T.pageHtml.empty : `${F.rows.length === total ? urls(total) : _(`${num(F.rows.length)} of ${urls(total)}`, `${num(F.rows.length)} de ${urls(total)}`)}, ${words ? `${_('sorted by', 'por')} ${words.label === 'URL' ? 'URL' : words.label.toLowerCase()}, ${F.dir > 0 ? words.asc : words.desc}` : _('in the order they arrived', 'en el orden en que llegaron')}.`;
  $('#t-clear').hidden = !(F.q || F.resp !== 'all' || F.issue !== 'any' || F.kind !== 'all');
  $('#t-news').hidden = true;
  const focused = document.activeElement?.dataset?.resp;
  $('#f-resp').innerHTML = [['all', '', () => true], ...LENSES.response].map(([key, mark, test]) => { const n = base.filter(test).length; return n || key === 'all' || key === F.resp ? `<li><button type="button" class="chip" data-resp="${key}" aria-pressed="${F.resp === key}">${mark ? sign(mark) : ''}<span>${key === 'all' ? T.all : T.lenses.response.groups[key].label}</span><b>${num(n)}</b></button></li>` : ''; }).join('');
  if (focused) $(`[data-resp="${focused}"]`)?.focus();
  $('#grid').setAttribute('aria-rowcount', F.rows.length + 1);
  $('#g-body').style.blockSize = `${F.rows.length * G.h}px`;
  drawRows(true);
}
/** While it crawls, the rows do not move under the pointer: it says how many more there are. */
function tableNews() {
  const more = JOB.n - F.seenN, b = $('#t-news');
  if (!b || more <= 0) return;
  if (F.rows.length < 12 && !$('#grid').matches(':focus-within')) return query({ stay: true });
  b.hidden = false;
  b.textContent = _(`${num(more)} more arrived: show them`, `Han llegado ${num(more)} más: verlas`);
}

const found = (p) => SEV.filter((s) => p[SEV_KEY[s]]).map((s) => `<span class="iss">${sign(SEV_SIGN[s])}${num(p[SEV_KEY[s]])}<span class="vh"> ${T.severity[s].noun(p[SEV_KEY[s]])}</span></span>`).join('');
const cellHtml = (c, p) => {
  switch (c.key) {
    case 'url': return `<span class="cut-t">${esc(p.path)}</span>${G.compact ? `<span class="sub cut-t">${p.h?.t ? said(p, p.h.t) : esc(aboutOf(F.C, p))}</span>` : ''}`;
    case 'status': return `${sign(markOf(p, 'response'))}${esc(statusShort(p))}`;
    case 'issues': return found(p);
    case 'title': return p.h?.t ? `<span class="cut-t">${said(p, p.h.t)}</span>` : `<span class="sub cut-t">${p.h && !unreadable(p) ? T.noTitle : esc(aboutOf(F.C, p))}</span>`;
    case 'index': return notForSearch(p) ? '' : p.ix ? T.yes : `<span class="cut-t">${T.no}, ${esc(whyNot(p))}</span>`;
    case 'depth': return p.d ?? '';
    case 'inl': return onlyLoaded(p) || F.C.live ? '' : num(p.n ?? 0);
    case 'ms': return p.ms == null ? '' : T.ms(p.ms);
    case 'size': return p.b == null ? '' : T.bytes(p.b);
    case 'words': return p.h?.w == null ? '' : num(p.h.w);
    case 'score': return p.ls == null ? '' : p.ls.toLocaleString(LANG === 'es' ? 'es-ES' : 'en-GB', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
    case 'desc': return p.h?.ds ? `<span class="cut-t">${said(p, p.h.ds)}</span>` : '';
    case 'type': return `<span class="cut-t">${esc((p.ct ?? '').split(';')[0])}</span>`;
    default: return '';
  }
};
function drawRows(force) {
  const grid = $('#grid'), body = $('#g-body');
  if (!grid || !F.rows) return;
  const head = $('.g-head').offsetHeight, from = Math.max(0, Math.floor(grid.scrollTop / G.h) - 8), to = Math.min(F.rows.length, Math.ceil((grid.scrollTop + grid.clientHeight - head) / G.h) + 8);
  if (!force && from === G.from && to === G.to) return;
  G.from = from; G.to = to;
  const open = S.sheet && $('#sheet').open ? S.sheet.list[S.sheet.pos] : -1;
  let html = '';
  for (let k = from; k < to; k++) {
    const p = F.rows[k];
    html += `<div class="g-row${k === F.at ? ' is-at' : ''}${p.i === open ? ' is-shown' : ''}" role="row" id="row-${k}" data-k="${k}" aria-rowindex="${k + 2}" style="translate:0 ${k * G.h}px">${G.cols.map((c) => `<div role="gridcell" class="g-${c.key}${c.num ? ' num' : ''}">${cellHtml(c, p)}</div>`).join('')}</div>`;
  }
  body.innerHTML = html;
  if (F.rows.length && F.at >= from && F.at < to) grid.setAttribute('aria-activedescendant', `row-${F.at}`); else grid.removeAttribute('aria-activedescendant');
}
function moveRow(k) {
  const grid = $('#grid'), head = $('.g-head').offsetHeight;
  F.at = Math.max(0, Math.min(F.rows.length - 1, k));
  const top = F.at * G.h, room = grid.clientHeight - head;
  if (top < grid.scrollTop) grid.scrollTop = top; else if (top + G.h > grid.scrollTop + room) grid.scrollTop = top + G.h - room;
  drawRows(true);
}
function gridKey(e) {
  if (e.target.id !== 'grid' || !F.rows.length) return;
  const step = Math.max(1, Math.floor(($('#grid').clientHeight - 40) / G.h) - 1);
  const to = { ArrowDown: F.at + 1, ArrowUp: F.at - 1, PageDown: F.at + step, PageUp: F.at - step, Home: 0, End: F.rows.length - 1 }[e.key];
  if (to != null) { e.preventDefault(); return moveRow(to); }
  if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); openSheet(F.rows[F.at].i, 'table'); }
}
