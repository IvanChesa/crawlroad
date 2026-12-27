// ------------------------------------------------------------ where one is
// screen: 'home', 'crawl' or 'other' (the other way of organising it).
// key: the crawl that is open, or 'job' for the one that is running.
// box: the open box of the strip. side: on a phone, which half is on screen.
const V = { screen: 'home', key: null, box: 'map', side: 'strip', first: false, many: false, options: false, closed: false, address: '' };
const JOBKEY = 'job';
const here = () => (V.key === JOBKEY ? JOB?.C : V.key ? crawlOf(V.key) : null);
const phone = matchMedia('(max-width: 52rem)');

/** Go somewhere. The screen is drawn again and the keyboard goes to its heading. */
function go(to, { keep, focus = true } = {}) {
  const from = V.screen + V.key;
  Object.assign(V, to);
  if (!keep) try { history.pushState({ ...V }, ''); } catch { /* a viewer without history: only the back button of the browser is lost */ }
  closeSheet(true);
  point(null);
  render();
  if (V.screen + V.key !== from) { scrollTo(0, 0); $('.strip-roll')?.scrollTo(0, 0); }
  if (focus) focusHeading();
}
addEventListener('popstate', (e) => { if (e.state) go(e.state, { keep: true }); });
function focusHeading() {
  const strip = V.screen === 'crawl' && phone.matches && V.side === 'strip';
  const to = strip ? $('.box[aria-current]') ?? $('.box') : $('#desk h1') ?? $('#stage h1');
  to?.focus({ preventScroll: !strip });
}

function render() {
  document.documentElement.lang = LANG;
  document.body.dataset.screen = V.screen;
  document.body.dataset.side = V.side;
  document.body.classList.toggle('is-closed', V.closed);
  $('#skip-desk').textContent = _('Skip to the open box', 'Saltar a la casilla abierta');
  $('#skip-desk').hidden = V.screen !== 'crawl';
  renderTop();
  const stage = $('#stage');
  if (V.screen === 'home') { stage.innerHTML = homeHtml(); homeReady(); return; }
  if (V.screen === 'other') { stage.innerHTML = otherHtml(); otherReady(); return; }
  stage.innerHTML = `<nav class="strip" id="strip" aria-label="${_('The crawl, box by box', 'El rastreo, casilla a casilla')}"></nav><main class="desk" id="desk" tabindex="-1"></main><div class="dock" id="dock"></div>`;
  renderStrip();
  renderDesk();
}

// ------------------------------------------------------------ the instrument
const hostOf = (C) => C.host;
/** What a crawl is called in a list: when it was made, and how it ended when that matters. */
const crawlName = (k) => {
  const m = rawOf(k.key), s = m.summary;
  return `${cap(when(m.started))}, ${urls(s.internal_urls)}${m.truncated ? _(' (limit)', ' (límite)') : m.interrupted ? _(' (stopped)', ' (detenido)') : ''}${k.note ? `, ${_(...k.note)}` : ''}`;
};
const siblings = (key) => KEPT.filter((k) => rawOf(k.key).seed === rawOf(key).seed);

function renderTop() {
  const C = V.screen === 'home' ? null : here(), live = V.key === JOBKEY && V.screen === 'crawl';
  const door = C && DOORS[C.key];
  let where = '';
  if (C) {
    const others = live || door ? [] : siblings(V.key);
    const picker = others.length > 1
      ? `<label class="top-when"><span class="vh">${_('Crawl', 'Rastreo')}</span><select id="pick-crawl">${others.map((k) => `<option value="${k.key}"${k.key === V.key ? ' selected' : ''}>${esc(crawlName(k))}</option>`).join('')}</select></label>`
      : `<span class="top-when is-text">${live ? _('Crawling now', 'Rastreando') : door ? _('Not kept', 'Sin guardar') : esc(crawlName(keptOf(V.key) ?? { key: V.key }))}</span>`;
    where = `<div class="top-where"><p class="top-site">${esc(C.host)}</p>${picker}</div>`;
  }
  const again = C && !live ? `<button type="button" class="btn" data-again="${C.key}">${_('Crawl again', 'Rastrear otra vez')}</button>` : '';
  $('#top').innerHTML = `<div class="top-row">
    ${C ? `<button type="button" class="brand" data-home>${icon('left')}<span>${_('Sites', 'Sitios')}</span></button>` : '<p class="brand">Crawlroad</p>'}
    ${where}
    <div class="top-tools"><div id="job-chip" class="job-slot">${jobChip()}</div>${again}<button type="button" class="btn" data-settings>${_('Settings', 'Ajustes')}</button></div>
  </div>
  <div id="trip" class="trip-slot">${live ? tripHtml() : ''}</div>
  ${V.closed ? `<div class="closed" role="alert"><p><b>${_('Crawlroad is closed.', 'Crawlroad está cerrado.')}</b> ${_('What is on this page can still be read. Open Crawlroad again to go on: this page will notice.', 'Lo que hay en esta página se puede seguir leyendo. Abre Crawlroad otra vez para continuar: esta página se dará cuenta.')}${V.lost ? ` ${_('The crawl that was running was lost: it is only written when it ends.', 'El rastreo que estaba en marcha se ha perdido: solo se escribe al terminar.')}` : ''}</p><button type="button" class="btn" data-reopen>${_('Try to connect', 'Intentar conectar')}</button></div>` : ''}`;
}

/** The counter of the instrument. The zeros in front are there, unlit, so the figures never move. */
function odometer(n, size = 5) {
  const s = String(n).padStart(size, '0'), lead = s.length - String(n).length;
  return `<span class="odo" aria-hidden="true">${[...s].map((d, i) => `<i${i < lead ? ' class="nil"' : ''}>${d}</i>`).join('')}</span><span class="vh">${num(n)}</span>`;
}

// ------------------------------------------------------------ the strip
const box = (id, { n = '', draw = '', title, sub = '', cls = '' }) => {
  const open = V.box === id;
  return `<li><button type="button" class="box ${cls}${open ? ' is-open' : ''}" data-box="${id}"${open ? ' aria-current="true"' : ''}><span class="box-n${String(n).length > 4 ? ' is-long' : ''}">${n}</span><span class="box-d">${draw}</span><span class="box-t"><b>${title}</b>${sub ? `<small>${sub}</small>` : ''}</span></button></li>`;
};
// Drawn on 56 by 48, over the road, which is a line of the box at x = 18.
const drawing = (html) => `<svg viewBox="0 0 56 48" aria-hidden="true" focusable="false">${html}</svg>`;
const DRAW = {
  start: drawing('<circle class="tipp" cx="18" cy="24" r="8"/>'),
  side: (kind) => drawing(`<g class="sign s-${kind}" transform="translate(30 14) scale(1.25)">${SIGNS[kind]}</g>`),
  posts: drawing('<path class="post-l" d="M31 15H51M31 24H51M31 33H45"/>'),
  fork: drawing('<path class="way" d="M18 44C18 28 26 24 38 24"/><path class="tipp" d="M37 16.5 48 24 37 31.5Z"/>'),
  end: drawing('<path class="way" d="M7 33H29" /><path class="tipp" d="M8 14H28L18 29Z"/>'),
  straight: '',
};
const ruleId = (r) => `r:${r.code}`;
/** The boxes of a crawl, in the order in which the road crosses them. */
const boxesOf = (C) => ['map', 'urls', ...(sinceBox(C) ? ['since'] : []), ...C.found.map(ruleId), 'quiet', ...(C.m.not_run?.length ? ['notrun'] : []), 'finish'];
const sinceBox = (C) => !!keptOf(C.key)?.since || siblings(C.key).length > 1;

function renderStrip() {
  const strip = $('#strip');
  if (!strip) return;
  const C = here();
  if (V.key === JOBKEY) { strip.innerHTML = liveStrip(C); return; }
  if (DOORS[C.key]) { strip.innerHTML = doorStrip(C); return; }
  const seen = ticksOf(C.key), D = sinceOf(C.key), roll = $('.strip-roll', strip)?.scrollTop ?? 0;
  const sm = C.m.summary;
  const problems = SEV.map((sev) => {
    const rules = C.found.filter((r) => r.sev === sev);
    if (!rules.length) return '';
    return `<h2 class="bar">${T.severity[sev].title}<span>${num(sm[`${sev}s`])}</span></h2><ol class="boxes">${rules.map((r) => {
      const fresh = D?.newBy.get(r.code)?.length ?? 0, done = seen.has(r.code);
      const sub = [fresh && _(`${num(fresh)} new`, `${num(fresh)} ${fresh === 1 ? 'nuevo' : 'nuevos'}`)].filter(Boolean).join('');
      return box(ruleId(r), {
        n: num(r.rows.length), draw: DRAW.side(SEV_SIGN[r.sev]), cls: done ? 'is-seen' : 'is-ahead',
        title: titleHtml(r.title), sub: `${sub}${done ? `<span class="done">${icon('tick')}${_('looked at', 'visto')}</span>` : ''}`,
      });
    }).join('')}</ol>`;
  }).join('');
  strip.innerHTML = `<ol class="boxes strip-head">
      ${box('map', { n: num(sm.internal_urls), draw: DRAW.start, title: _('The crawl', 'El rastreo'), sub: _('depth map', 'mapa de profundidad'), cls: 'is-first is-seen' })}
      ${box('urls', { draw: DRAW.posts, title: T.pageHtml.urlsTitle, sub: _('search and filter', 'buscar y filtrar'), cls: 'is-seen' })}
      ${sinceBox(C) ? box('since', { n: D ? `${D.counts.end - D.counts.start > 0 ? '+' : D.counts.end < D.counts.start ? '−' : ''}${num(Math.abs(D.counts.end - D.counts.start))}` : '', draw: DRAW.fork, title: _('What has changed', 'Qué ha cambiado'), sub: D ? _(`pages to index, since ${when(D.was.started)}`, `páginas indexables, desde ${when(D.was.started)}`) : _('compare it with another crawl', 'compáralo con otro rastreo'), cls: 'is-seen' }) : ''}
    </ol>
    <div class="strip-roll">
      ${problems || `<p class="strip-none">${sign('ok')}${_('No problems on this road.', 'Ningún problema en esta ruta.')}</p>`}
      <h2 class="bar is-thin">${_('The other checks', 'Las otras comprobaciones')}</h2>
      <ol class="boxes">
        ${box('quiet', { n: num(C.quiet.length), title: _('Found nothing', 'No han encontrado nada'), cls: 'is-seen' })}
        ${C.m.not_run?.length ? box('notrun', { n: num(C.m.not_run.length), title: _('Did not run', 'No se han hecho'), sub: _('they need the whole site', 'necesitan el sitio entero'), cls: 'is-ahead' }) : ''}
      </ol>
    </div>
    <ol class="boxes strip-foot">${box('finish', { draw: DRAW.end, title: _('Hand it over', 'Entregarlo'), sub: _('report and files', 'informe y archivos'), cls: `is-last ${C.found.every((r) => seen.has(r.code)) ? 'is-seen' : 'is-ahead'}` })}</ol>`;
  $('.strip-roll', strip).scrollTop = roll;
  const openBox_ = $('.strip-roll .is-open', strip);
  if (openBox_ && strip.offsetParent) { const inner = $('.strip-roll', strip), a = openBox_.getBoundingClientRect(), b = inner.getBoundingClientRect(); if (a.top < b.top + 80) inner.scrollTop += a.top - b.top - 80; else if (a.bottom > b.bottom - 60) inner.scrollTop += a.bottom - b.bottom + 60; }
}

function openBox(id, focus = true) { go({ box: id, side: 'desk' }, { focus }); }

/** Look at a problem and go on to the next one that nobody has looked at. */
function tick(code) {
  const C = here(), seen = ticksOf(C.key);
  const open = C.found.filter((r) => !seen.has(r.code) || r.code === code), at = open.findIndex((r) => r.code === code);
  if (seen.has(code)) { seen.delete(code); renderStrip(); renderDesk(); focusHeading(); return say(_('Left to look at again.', 'Pendiente otra vez.')); }
  seen.add(code);
  const next = open[at + 1] ?? open.find((r) => r.code !== code);
  openBox(next ? ruleId(next) : 'finish');
  const left = C.found.length - seen.size;
  say(left ? _(`${num(left)} to go.`, `Quedan ${num(left)}.`) : _('That was the last one.', 'Era el último.'));
}

// ------------------------------------------------------------ questions
/** A dialog with a question. The button that does it says what it does. */
function ask(html, onClose) {
  const d = $('#ask');
  d.innerHTML = `<form method="dialog">${html}</form>`;
  d.onclose = () => onClose?.(d.returnValue);
  d.returnValue = '';
  d.showModal();
}
const lead = (title, text) => `<h1 id="ask-h">${title}</h1>${text ? `<p>${text}</p>` : ''}`;

function settings() {
  const theme = document.documentElement.dataset.theme ?? '';
  const pick = (name, value, options) => `<div class="seg" role="radiogroup" aria-labelledby="set-${name}">${options.map(([v, label]) => `<label><input type="radio" name="${name}" value="${v}"${v === value ? ' checked' : ''}><span>${label}</span></label>`).join('')}</div>`;
  ask(`${lead(_('Settings', 'Ajustes'))}
    <dl class="settings">
      <div><dt id="set-lang">${_('Language', 'Idioma')}</dt><dd>${pick('lang', LANG, [['en', 'English'], ['es', 'Español']])}<p>${_('Of the application. Each report asks for its own.', 'De la aplicación. Cada informe pregunta por el suyo.')}</p></dd></div>
      <div><dt id="set-theme">${_('Appearance', 'Aspecto')}</dt><dd>${pick('theme', theme, [['', _('Like the computer', 'Como el equipo')], ['light', _('Light', 'Claro')], ['dark', _('Dark', 'Oscuro')]])}</dd></div>
      <div><dt>${_('Where crawls are kept', 'Dónde se guardan los rastreos')} ${notYet()}</dt><dd><p><code class="u">C:\\Users\\you\\Crawlroad</code></p><p>${_(`${KEPT.length} crawls, ${T.bytes(keptSize())}. Nothing in this folder leaves the computer, and Crawlroad deletes nothing on its own.`, `${KEPT.length} rastreos, ${T.bytes(keptSize())}. Nada de esta carpeta sale del equipo, y Crawlroad no borra nada por su cuenta.`)}</p><p class="row"><button type="button" class="btn" data-mock="${_('the folder would open', 'se abriría la carpeta')}">${_('Open the folder', 'Abrir la carpeta')}</button><button type="button" class="btn" data-mock="${_('you would choose another folder', 'elegirías otra carpeta')}">${_('Use another folder', 'Usar otra carpeta')}</button></p></dd></div>
      <div><dt>Crawlroad 0.1.0</dt><dd><p>${_('Closing this page does not close the program. This does:', 'Cerrar esta página no cierra el programa. Esto sí:')}</p><p><button type="button" class="btn" data-quit>${_('Quit Crawlroad', 'Salir de Crawlroad')}</button></p></dd></div>
    </dl>
    <p class="ask-do"><button class="btn is-main" value="">${_('Done', 'Hecho')}</button></p>`);
}
const keptSize = () => KEPT.reduce((n, k) => n + sizeOf(k.key), 0);
const sizeOf = (key) => rawOf(key).files?.['crawl.json'] ?? 0;

function askDelete(key) {
  const k = keptOf(key), m = rawOf(key), host = new URL(m.seed).host;
  const last = siblings(key).length === 1;
  ask(`${lead(_('Delete this crawl?', '¿Borrar este rastreo?'), `<b>${esc(host)}</b>, ${esc(crawlName(k))}`)}
    <p>${_(`It takes ${T.bytes(sizeOf(key))}. It goes to the Recycle Bin, so it can still be brought back from there.`, `Ocupa ${T.bytes(sizeOf(key))}. Va a la papelera, así que todavía se puede recuperar desde allí.`)}${last ? ` ${_('It is the only crawl of this site: there will be nothing to compare the next one with.', 'Es el único rastreo de este sitio: no habrá con qué comparar el siguiente.')}` : ''}</p>
    <p class="ask-do"><button class="btn" value="" autofocus>${_('Keep it', 'Conservarlo')}</button><button class="btn is-main" value="yes">${_('Delete the crawl', 'Borrar el rastreo')}</button></p>`, (answer) => {
    if (answer !== 'yes') return;
    KEPT.splice(KEPT.indexOf(k), 1);
    for (const other of KEPT) if (other.since === key) delete other.since;
    if (V.key === key) go({ screen: 'home', key: null }); else { render(); $('#stage h1')?.focus(); }
    toast(_('Crawl deleted. It is in the Recycle Bin.', 'Rastreo borrado. Está en la papelera.'));
  });
}
