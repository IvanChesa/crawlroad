// ------------------------------------------------------------ what has changed
/** The state of a URL in one of the two crawls: a sign and a few words. */
function stateHtml(D, row) {
  if (!row) return `<span class="nil">${_('Not there', 'No estaba')}</span>`;
  const code = row.s ? `${row.s} ${T.reasons[row.s] ?? ''}`.trim() : '', origin = new URL(D.seed).origin, u = (x) => `<span class="u">${brk(String(x).replace(origin, ''))}</span>`;
  if (row.rb) return `${sign('blocked')}${T.blocked}`;
  if (!row.s) return `${sign('broken')}${T.noAnswer}`;
  if (row.s >= 400) return `${sign('broken')}${esc(code)}`;
  if (row.r) return `${sign('redirect')}${row.s} ${_('to', 'a')} ${u(row.r)}`;
  if (row.ix) return `${sign('ok')}${_(`${code}, can be indexed`, `${code}, se puede indexar`)}`;
  if (row.why === 'canonicalised') return `${sign('note')}${code}, ${_('canonical to', 'canónica a')} ${u(row.c)}`;
  return `${sign(row.why ? 'note' : 'file')}${code}${row.why ? `, ${esc(T.why[row.why] ?? row.why)}` : ''}`;
}
/** Two texts with the words that went and the ones that came. */
function wordsApart(a, b) {
  if (a == null || b == null) return [a == null ? null : esc(a), b == null ? null : esc(b)];
  const cut = (s) => s.match(/\s+|[^\s]+/g) ?? [], x = cut(a), y = cut(b), n = x.length, m = y.length, L = Array.from({ length: n + 1 }, () => new Uint16Array(m + 1));
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) L[i][j] = x[i] === y[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  const keepX = new Set(), keepY = new Set();
  for (let i = 0, j = 0; i < n && j < m;) if (x[i] === y[j]) { keepX.add(i++); keepY.add(j++); } else if (L[i + 1][j] >= L[i][j + 1]) i++; else j++;
  const mark = (words, keep, tag) => words.map((w, i) => (keep.has(i) || !w.trim() ? esc(w) : `<${tag}>${esc(w)}</${tag}>`)).join('').replace(new RegExp(`</${tag}>(\\s+)<${tag}>`, 'g'), '$1');
  return [mark(x, keepX, 'del'), mark(y, keepY, 'ins')];
}
function pairsHtml(D, u) {
  const ch = u.ch ?? [], rows = [];
  if (!u.was || !u.now || !ch.length || ['status', 'redirect', 'index'].some((k) => ch.includes(k))) rows.push([T.sheet.status, stateHtml(D, u.was), stateHtml(D, u.now)]);
  for (const [field, key, name] of [['title', 't', T.sheet.title], ['description', 'ds', T.sheet.description], ['heading', 'h1', T.sheet.heading]]) {
    if (!ch.includes(field)) continue;
    const [a, b] = wordsApart(u.was[key], u.now[key]), text = (html, row) => (html == null ? `<span class="nil">${T.none}</span>` : inLang(row.lang, html));
    rows.push([name, text(a, u.was), text(b, u.now)]);
  }
  if (!rows.length) rows.push([T.sheet.canonical, esc(u.was.c === 1 ? T.sheet.thisUrl : u.was.c ?? T.none), esc(u.now.c === 1 ? T.sheet.thisUrl : u.now.c ?? T.none)]);
  return `<dl class="pairs">${rows.map(([name, a, b]) => `<div><dt>${name}</dt><dd><span class="was"><i>${_('Before', 'Antes')}</i><span>${a}</span></span><span class="now"><i>${_('Now', 'Ahora')}</i><span>${b}</span></span></dd></div>`).join('')}</dl>`;
}
const STEP_SIGN = { broken: 'broken', noindex: 'note', blocked: 'blocked', canonical: 'note', redirect: 'redirect', unreadable: 'broken', refresh: 'redirect' };
const ROAD = {
  start: '<circle class="tipp" cx="40" cy="26" r="12"/>',
  end: '<path class="tipp" d="M23 40H57L40 68Z"/><path class="way" d="M20 74H60"/>',
  out: (kind) => `<path class="way" d="M40 2C40 32 52 44 74 44H82"/><path class="tipp" d="M80 31 98 44 80 57Z"/><g class="sign s-${kind}" transform="translate(102 33) scale(1.4)">${SIGNS[kind]}</g>`,
  gone: '<path class="way" d="M40 2C40 32 52 44 74 44H86"/><path class="way" d="M88 28V60"/>',
  in: '<path class="way" d="M4 18H12C32 18 40 32 40 58"/>',
  changed: '<path class="post-l" d="M40 44H70"/><rect class="post" x="70" y="24" width="42" height="38"/><path class="post-l" d="M77 36H105M77 44H99M77 52H105"/>',
  same: '',
};
const openLegs = new Set();
function sinceDesk(C) {
  const D = sinceOf(C.key), others = siblings(C.key).filter((k) => k.key !== C.key), from = D?.from;
  const picker = `<label class="field"><span>${_('Compared with', 'Comparado con')}</span><select id="pick-since">${from ? '' : `<option value="">${_('Choose a crawl', 'Elige un rastreo')}</option>`}${others.map((k) => `<option value="${k.key}"${k.key === from ? ' selected' : ''}>${esc(crawlName(k))}</option>`).join('')}</select></label>`;
  if (!D) return `<div class="desk-in"><h1 tabindex="-1">${_('What has changed', 'Qué ha cambiado')}</h1><p class="big">${_('Choose the crawl to compare this one with.', 'Elige con qué rastreo se compara este.')}</p>${picker}</div>`;
  const P = D.problems, sevOf = (rows, sev) => rows.filter(([r]) => local(DATA.rules[D.rules[r]])[0] === sev).length;
  const still = (sev) => P.still.reduce((n, [r, k]) => n + (local(DATA.rules[D.rules[r]])[0] === sev ? k : 0), 0);
  const origin = new URL(D.seed).origin, short = (u) => (u.startsWith(origin) ? u.slice(origin.length) : u);
  const link = (i) => { const u = D.urls[i], p = C.index.get(u.u); return p != null ? urlButton(C, p) : `<span class="u">${brk(short(u.u))}</span>`; };
  let total = D.counts.start;
  const leg = (id, n, under, draw, title, text, list) => {
    const open = openLegs.has(id);
    return `<li class="leg"><div class="leg-n"><b>${n}</b><span>${under}</span></div><div class="leg-d"><svg viewBox="0 0 130 84" aria-hidden="true">${draw}</svg></div><div class="leg-t"><h3>${esc(title)}</h3>${text ? `<p>${esc(text)}</p>` : ''}${list?.length ? `<ul class="moves">${list.slice(0, open ? 200 : 2).map((i) => `<li>${link(i)}${pairsHtml(D, D.urls[i])}</li>`).join('')}</ul>${list.length > 2 ? `<p><button type="button" class="linkbtn" data-leg="${id}" aria-expanded="${open}">${open ? _('Show fewer', 'Ver menos') : _(`See the ${num(list.length)}`, `Ver las ${num(list.length)}`)}</button></p>` : ''}` : ''}</div></li>`;
  };
  const totalWords = (n) => _(`total ${num(n)}`, `total ${num(n)}`), pages = (n) => count(n, _('page', 'página'), _('pages', 'páginas'));
  const legs = [leg('start', num(total), _('pages', 'páginas'), ROAD.start, _(`${pages(total)} could be indexed`, `${pages(total)} se podían indexar`), cap(when(D.was.started)))];
  for (const { k, t, why, list } of D.steps) {
    const comes = ['back', 'added', 'appeared', 'inunknown'].includes(k);
    total += (comes ? 1 : -1) * list.length;
    legs.push(leg(k, `${comes ? '+' : '−'}${num(list.length)}`, totalWords(total), comes ? ROAD.in : k === 'gone' || !STEP_SIGN[k] ? ROAD.gone : ROAD.out(STEP_SIGN[k]), t, why, list));
  }
  if (D.changed.length) legs.push(leg('changed', num(D.changed.length), _('stay', 'siguen'), ROAD.changed, _(`${pages(D.changed.length)} still there, with something changed`, `${pages(D.changed.length)} siguen ahí, con algo cambiado`), '', D.changed));
  if (D.counts.straight) legs.push(leg('same', num(D.counts.straight), _('stay', 'siguen'), ROAD.same, _(`${pages(D.counts.straight)} went straight on`, `${pages(D.counts.straight)} han seguido recto`), _('Nothing of what is compared is different.', 'Nada de lo que se compara es distinto.')));
  legs.push(leg('end', num(D.counts.end), _('pages', 'páginas'), ROAD.end, _(`${pages(D.counts.end)} can be indexed`, `${pages(D.counts.end)} se pueden indexar`), cap(when(D.now.started))));
  const list = (by, goes, id) => { const items = [...by].map(([code, rows]) => { const [sev, title] = local(DATA.rules[code]); return [SEV.indexOf(sev), `<li>${sign(SEV_SIGN[sev])}${goes && C.found.some((r) => r.code === code) ? `<button type="button" class="linkbtn" data-box="r:${code}">${titleHtml(title)}</button>` : `<span>${titleHtml(title)}</span>`}<b>${num(rows.length)}</b></li>`]; }).sort((a, b) => a[0] - b[0]).map((x) => x[1]), open = openLegs.has(id), few = 6;
    return `<ul class="fates">${items.slice(0, open || items.length < few + 2 ? 99 : few).join('')}</ul>${items.length < few + 2 ? '' : `<p><button type="button" class="linkbtn" data-leg="${id}" aria-expanded="${open}">${open ? _('Show fewer', 'Ver menos') : _(`See the ${items.length} problems`, `Ver los ${items.length} problemas`)}</button></p>`}`; };
  const marks = { same: ['ok'], calm: ['ok'], better: ['ok'], mixed: ['broken', 'ok'], worse: ['broken'] }[D.verdict];
  return `<div class="desk-in is-since"><h1 tabindex="-1" class="verdict"><span class="signs">${marks.map(sign).join('')}</span><span>${esc(D.says)}</span></h1><p class="facts-line">${esc(D.facts)}</p>
    <div class="row since-tools">${picker}<button type="button" class="btn" data-mock="${_('the change report would open in another tab', 'el informe de cambios se abriría en otra pestaña')}">${_('Open the change report', 'Abrir el informe de cambios')}</button></div>
    ${D.differs.length ? `<div class="cut is-list"><p><b>${esc(D.apart)}</b></p><ul>${D.differs.map((d) => `<li><b>${esc(d.what)}</b> ${esc(d.so)}</li>`).join('')}</ul></div>` : ''}
    <div class="since-top"><section><h2>${_('Problems', 'Problemas')}</h2><table class="score"><thead><tr><td></td><th scope="col">${_('New', 'Nuevos')}</th><th scope="col">${_('Solved', 'Resueltos')}</th><th scope="col">${_('Still there', 'Siguen')}</th></tr></thead><tbody>${SEV.map((s) => `<tr><th scope="row">${sign(SEV_SIGN[s])}${T.severity[s].title}</th>${[sevOf(P.new, s), sevOf(P.solved, s), still(s)].map((n, k) => `<td class="${n && k < 2 ? '' : 'is-quiet'}">${num(n)}</td>`).join('')}</tr>`).join('')}</tbody></table></section>
      ${D.newBy.size ? `<section><h2>${_('What is new', 'Lo nuevo')}</h2>${list(D.newBy, true, 'new')}</section>` : ''}
      ${D.solvedBy.size ? `<section><h2>${_('What was solved', 'Lo resuelto')}</h2>${list(D.solvedBy, false, 'solved')}</section>` : ''}</div>
    <h2>${_('Pages that can be indexed', 'Páginas que se pueden indexar')}</h2><ol class="road">${legs.join('')}</ol></div>`;
}
