// ------------------------------------------------------------ a crawl that runs
// The mockup plays a real crawl again: the same URLs in the same order, each one
// with the time that it took. The made-up one of 10,000 goes fast: it says so.
let JOB = null, WAITING = null;
const LAST = 9;

/** When each answer comes, from the time that each one took, with the same number at once and the same pause. */
function timetable(m) {
  const { concurrency, delay_ms: pause } = m.settings, free = Array(concurrency).fill(0), ends = [];
  let last = -pause;
  const out = m.pages.map((p, i) => {
    const slot = free.indexOf(Math.min(...free));
    const from = Math.max(free[slot], last + pause, p.via != null ? ends[p.via] ?? 0 : 0);
    last = from;
    const end = from + Math.max(p.ms ?? 4, 1);
    free[slot] = end;
    ends[i] = end;
    return [end, i];
  }).sort((a, b) => a[0] - b[0]);
  return { out, total: out.at(-1)[0] };
}

function startCrawl(key) {
  if (JOB?.state === 'running') {
    WAITING = key;
    toast(_(`It will start when ${JOB.C.host} ends.`, `Empezará cuando termine ${JOB.C.host}.`));
    return V.screen === 'home' ? render() : renderTop();
  }
  const m = local(rawOf(key)), { out, total } = timetable(m);
  const { origin, host } = new URL(m.seed);
  const C = { key: JOBKEY, m, origin, host, pages: m.pages, index: new Map(m.pages.map((p, i) => [p.u, i])), bands: [], rules: [], live: true, htmlPages: 0 };
  C.pages.forEach((p, i) => Object.assign(p, { i, err: 0, warn: 0, note: 0, iss: [], w8: 0, cls: classOf(p), path: shortOf(C, p.u), arrived: false }));
  for (const p of C.pages) p.lc = `${p.u} ${p.h?.t ?? ''}`.toLowerCase();
  // The checks take what is left of the time that the crawl really took.
  const took = m.duration * 1000, speed = m.synthetic ? took / 60000 : 1;
  JOB = {
    key, C, out, speed, stretch: Math.max(0.2, (took * 0.985) / Math.max(total, 1)), at: performance.now(), n: 0, known: 1, state: 'running', order: [],
    counts: { broken: 0, redirect: 0, blocked: 0 }, last: [], saidAt: 0, drawnAt: 0, seconds: 0,
  };
  if (DOORS[key]) JOB.stretch = 1, JOB.door = true, JOB.out = [[took, 0]];
  go({ screen: 'crawl', key: JOBKEY, box: 'map', side: phone.matches ? 'desk' : 'strip', options: false, first: false });
  say(_(`Crawling ${host}.`, `Rastreando ${host}.`));
  clearTimeout(JOB.timer);
  beat();
}

/** One beat of the crawl: take what came since the last one, and draw it a few times a second at most. */
function beat() {
  const J = JOB;
  if (!J || J.state !== 'running') return;
  const now = performance.now(), t = (now - J.at) * J.speed;
  J.seconds = t / 1000;
  const { C } = J, news = [];
  while (J.n < J.out.length && J.out[J.n][0] * J.stretch <= t) {
    const p = C.pages[J.out[J.n][1]];
    p.arrived = true;
    J.order.push(p.i);
    news.push(p);
    if (p.cls !== 'ok') J.counts[p.cls]++;
    J.n++;
    const key = p.x ? 'external' : p.d ?? 'unlinked';
    let band = C.bands.find((b) => b.key === key);
    if (!band) {
      band = bandOf(key, []);
      const place = (k) => (k === 'external' ? 1e6 : k === 'unlinked' ? 1e5 : k);
      C.bands.push(band);
      C.bands.sort((a, b) => place(a.key) - place(b.key));
    }
    band.cells.push(p.i);
  }
  if (news.length) {
    J.last = [...news.slice(-LAST).reverse(), ...J.last].slice(0, LAST);
    // Known so far: what answered, and what the pages that answered link to.
    J.known = Math.max(J.n, C.pages.reduce((n, p) => n + (p.arrived || (p.via != null && C.pages[p.via].arrived) ? 1 : 0), 0));
  }
  if (V.key === JOBKEY && V.screen === 'crawl') paintLive(news.length > 0, now); else paintAway(now);
  if (now - J.saidAt > 15000) { J.saidAt = now; if (J.n > 1) say(_(`${urls(J.n)} so far, at least ${num(J.known - J.n)} to go.`, `${urls(J.n)} por ahora, quedan al menos ${num(J.known - J.n)}.`)); }
  if (J.n >= J.out.length && t >= J.C.m.duration * 1000) return endCrawl(J.key);
  J.timer = setTimeout(beat, calm.matches ? 500 : 100);
}

function endCrawl(key) {
  JOB.state = 'done';
  JOB.result = key;
  if (!DOORS[key] && !keptOf(key)) {
    const before = KEPT.find((k) => rawOf(k.key).seed === rawOf(key).seed);
    KEPT.unshift({ key, ...(before && DATA.diffs[key] ? { since: before.key } : {}) });
  }
  const C = crawlOf(key), n = C.m.summary;
  if (V.key === JOBKEY && V.screen === 'crawl') {
    // The page is the same one: the strip fills up and nobody is moved from where they were.
    const had = $('#desk')?.contains(document.activeElement) || $('#top').contains(document.activeElement), y = $('#desk')?.scrollTop ?? 0;
    V.key = key;
    if (!['map', 'urls'].includes(V.box)) V.box = 'map';
    JOB = null;
    render();
    document.body.classList.add('has-ended');
    if (!DOORS[key]) $('#desk').scrollTop = y;
    if (had || DOORS[key]) focusHeading();
  } else if (V.screen === 'home') render(); else renderTop();
  say(DOORS[key] ? $('#desk h1')?.textContent ?? '' : _(`Crawl finished: ${T.severity.error.count(n.errors)}, ${T.severity.warning.count(n.warnings)}, ${T.severity.notice.count(n.notices)}.`, `Rastreo terminado: ${T.severity.error.count(n.errors)}, ${T.severity.warning.count(n.warnings)}, ${T.severity.notice.count(n.notices)}.`));
  if (WAITING) { const next = WAITING; WAITING = null; const at = { ...V }; startCrawl(next); go(at, { focus: false }); }
}

function askStop() {
  const J = JOB;
  ask(`${lead(_('Stop the crawl?', '¿Parar el rastreo?'), _('Crawlroad runs the checks on what it has asked for so far, and keeps the crawl.', 'Crawlroad hace las comprobaciones sobre lo que ha pedido hasta ahora, y guarda el rastreo.'))}
    <p>${_('It cannot go on later from where it stopped. The checks that need the whole site, such as pages that nobody links to, do not run.', 'No se puede seguir más tarde desde donde paró. Las comprobaciones que necesitan el sitio entero, como las páginas a las que nadie enlaza, no se hacen.')}</p>
    <p class="ask-do"><button class="btn" value="" autofocus>${_('Keep crawling', 'Seguir rastreando')}</button><button class="btn is-main" value="yes">${_('Stop and keep it', 'Parar y guardarlo')}</button></p>
    <p class="ask-other"><button class="linkbtn" value="no">${_('Stop and throw it away', 'Parar y tirarlo')}</button> ${notYet()}</p>`, (answer) => {
    if (JOB !== J || J.state !== 'running') return;
    if (answer === 'yes') stopNow();
    if (answer === 'no') { JOB = null; go({ screen: 'home', key: null }); toast(_('Crawl stopped. Nothing was kept.', 'Rastreo parado. No se ha guardado nada.')); }
  });
}
function stopNow() {
  const key = `${JOB.key}-stopped`;
  models[key] = stoppedAt(JOB.key, JOB.order, JOB.seconds);
  models[key].files = null;
  cache.delete(`${key} en`); cache.delete(`${key} es`);
  const old = keptOf(key);
  if (old) KEPT.splice(KEPT.indexOf(old), 1);
  endCrawl(key);
}

// ------------------------------------------------------------ on screen
const minutes = (s) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
const phase = (J) => {
  if (J.door) return _('Waiting for the first answer', 'Esperando la primera respuesta');
  if (!J.n) return _('Reading robots.txt and the sitemap', 'Leyendo robots.txt y el sitemap');
  if (J.n >= J.out.length) return _('Running the 68 checks', 'Haciendo las 68 comprobaciones');
  return J.C.pages[J.out[Math.min(J.n, J.out.length - 1)][1]].lo ? _('Asking for the CSS, the scripts and the fonts', 'Pidiendo el CSS, los scripts y las fuentes') : _('Following the links', 'Siguiendo los enlaces');
};
/** The instrument while it counts: the biggest thing on the screen. */
function tripHtml() {
  const J = JOB;
  return `<div class="trip"><p class="trip-n" id="trip-n">${odometer(J.n)}<span class="trip-u">${_('URLs answered', 'URL respondidas')}</span></p>
    <div class="trip-t"><p class="trip-phase"><span id="trip-phase">${phase(J)}</span> ${notYet()}</p>
      <div class="trip-road" aria-hidden="true"><i id="trip-done"></i></div>
      <p class="trip-facts"><span id="trip-left"></span><span id="trip-time"></span></p>
      ${J.C.m.synthetic ? `<p class="flag">${_('Made-up site. This crawl would take an hour: here it goes in one minute.', 'Sitio inventado. Este rastreo duraría una hora: aquí va en un minuto.')}</p>` : ''}</div>
    <button type="button" class="btn is-stop" data-stop>${_('Stop', 'Parar')}</button></div>`;
}
function paintTrip() {
  const J = JOB, left = Math.max(0, J.known - J.n);
  if (!$('#trip-n')) return;
  $('#trip-n .odo').outerHTML = odometer(J.n).split('<span class="vh">')[0];
  $('#trip-n .vh').textContent = num(J.n);
  const words = phase(J);
  if ($('#trip-phase').textContent !== words) $('#trip-phase').textContent = words;
  $('#trip-left').textContent = J.door ? '' : left ? _(`at least ${num(left)} to go`, `quedan al menos ${num(left)}`) : _('nothing left that it knows of', 'no queda nada que conozca');
  $('#trip-time').textContent = minutes(J.seconds);
  $('#trip-done').style.inlineSize = `${J.door ? 0 : (100 * J.n) / Math.max(J.known, 1)}%`;
}

function paintLive(news, now) {
  const J = JOB;
  paintTrip();
  if (!news) return;
  // The map is drawn four times a second at most, and less often when it is large.
  if (now - J.drawnAt < (J.n > 2000 ? 700 : 240) && J.n < J.out.length) return;
  J.drawnAt = now;
  if (V.box === 'map' && $('#roadbook')) { if (M.C !== J.C || M.bands.length !== J.C.bands.length) mountMap(J.C); else layoutMap(true); paintLast(); }
  if (V.box === 'urls') tableNews();
  for (const kind of ['broken', 'redirect', 'blocked']) { const b = $(`[data-live="${kind}"]`); if (b) b.textContent = num(J.counts[kind]); }
}
let awayAt = 0;
function paintAway(now) {
  if (now - awayAt < 480) return;
  awayAt = now;
  for (const slot of $$('.job-n')) slot.innerHTML = odometer(JOB.n);
}
const paintLast = () => { const el = $('#last'); if (el) el.innerHTML = lastHtml(); };
const lastHtml = () => JOB.last.map((p) => `<li>${sign(markOf(p, 'response'))}<b>${esc(statusShort(p))}</b><span class="u">${esc(p.path)}</span><span class="ms">${p.ms == null ? '' : T.ms(p.ms)}</span></li>`).join('');

function liveStrip(C) {
  const J = JOB;
  const item = (kind, title) => `<li><button type="button" class="box is-ahead" data-live-filter="${kind}"><span class="box-n" data-live="${kind}">${num(J.counts[kind])}</span><span class="box-d">${DRAW.side(kind)}</span><span class="box-t"><b>${title}</b></span></button></li>`;
  return `<ol class="boxes strip-head">${box('map', { draw: DRAW.start, title: _('The crawl', 'El rastreo'), sub: _('running', 'en marcha'), cls: 'is-first is-seen' })}${box('urls', { draw: DRAW.posts, title: T.pageHtml.urlsTitle, sub: _('the ones so far', 'las que hay hasta ahora'), cls: 'is-seen' })}</ol>
    <div class="strip-roll"><h2 class="bar">${_('As it arrives', 'Según llega')}</h2><ol class="boxes">${J.door ? '' : item('broken', T.lenses.response.groups.broken.label) + item('redirect', T.lenses.response.groups.redirect.label) + item('blocked', T.lenses.response.groups.blocked.label)}</ol>
    <h2 class="bar is-thin">${_('When it ends', 'Al terminar')}</h2><ol class="boxes"><li class="box is-ahead"><span class="box-n">68</span><span class="box-d"></span><span class="box-t"><b>${_('checks', 'comprobaciones')}</b><small>${_('They need to see how the pages are linked, so they wait until the crawl ends. The problems will be here.', 'Necesitan ver cómo se enlazan las páginas, así que esperan a que termine el rastreo. Los problemas saldrán aquí.')}</small></span></li></ol></div>
    <ol class="boxes strip-foot"><li class="box is-ahead is-last"><span class="box-n"></span><span class="box-d">${DRAW.end}</span><span class="box-t"><b>${_('Hand it over', 'Entregarlo')}</b><small>${_('when it ends', 'cuando termine')}</small></span></li></ol>`;
}
function liveDesk(C) {
  return `<div class="desk-in"><h1 tabindex="-1" class="vh">${_('Crawling', 'Rastreando')} ${esc(C.host)}</h1>
    ${JOB.door ? `<p class="wait">${_('If the server does not answer in 20 seconds, Crawlroad stops waiting.', 'Si el servidor no responde en 20 segundos, Crawlroad deja de esperar.')}</p>` : `<div class="live"><section><h2>${T.pageHtml.mapTitle}</h2><p class="small">${_('One mark is one URL, in the row of the clicks it takes to reach it.', 'Cada marca es una URL, en la fila de los clics que hacen falta para llegar.')}</p>${legendHtml()}${mapHtml()}</section>
    <section class="last"><h2>${_('Last answers', 'Últimas respuestas')}</h2><ol id="last">${lastHtml()}</ol></section></div>`}</div>`;
}

/** The crawl that runs, or that just ended, seen from anywhere else. */
function jobChip() {
  if (!JOB || (V.key === JOBKEY && V.screen === 'crawl')) return '';
  const host = esc(JOB.C.host);
  if (JOB.state === 'running') return `<button type="button" class="job" data-watch aria-label="${_('Watch the crawl of', 'Ver el rastreo de')} ${host}"><span class="job-n">${odometer(JOB.n)}</span><span class="job-t"><b>${host}</b><small>${_('crawling', 'rastreando')}${WAITING ? _(', one waiting', ', uno en espera') : ''}</small></span></button>`;
  const n = rawOf(JOB.result).summary;
  return `<button type="button" class="job is-done" data-result><span class="job-t"><b>${host}</b><small>${DOORS[JOB.result] ? _('could not be crawled', 'no se ha podido rastrear') : _('finished', 'terminado')}</small></span>${DOORS[JOB.result] ? sign('blocked') : tally(n)}</button>`;
}
/** The same, as the first row of the sites. */
const jobRow = () => (JOB?.state !== 'running' ? '' : `<li class="site is-running"><div class="site-row"><div class="site-road is-ahead" aria-hidden="true"></div><div class="site-t"><h3><button type="button" class="site-name" data-watch>${esc(JOB.C.host)}</button></h3><p>${_('Crawling now', 'Rastreando ahora')}${WAITING ? `. ${_('Waiting for its turn:', 'Esperando su turno:')} ${esc(new URL(rawOf(WAITING).seed).host)}` : ''}</p></div><span class="job-n">${odometer(JOB.n)}</span><div class="site-do"><button type="button" class="btn" data-watch>${_('Watch it', 'Verlo')}</button><button type="button" class="btn" data-stop>${_('Stop', 'Parar')}</button></div></div></li>`);

// ------------------------------------------------------------ a site that does not let it in
function doorStrip(C) {
  return `<ol class="boxes strip-head">${box('map', { draw: DRAW.start, title: _('The crawl', 'El rastreo'), sub: _('it did not start', 'no ha empezado'), cls: 'is-first is-seen' })}</ol><div class="strip-roll"><ol class="boxes"><li class="box is-ahead"><span class="box-n"></span><span class="box-d"></span><span class="box-t"><small>${_('There is nothing here because no page was read.', 'Aquí no hay nada porque no se ha leído ninguna página.')}</small></span></li></ol></div>`;
}
function doorDesk(C) {
  const p = C.pages[0], host = esc(C.host);
  const said_ = {
    'door-dns': {
      mark: 'broken', title: _(`There is no site at ${host}`, `No hay ningún sitio en ${host}`), text: _('The name does not lead to any server.', 'El nombre no lleva a ningún servidor.'),
      todo: [_('Look at how the address is written.', 'Mira cómo está escrita la dirección.'), _('If the domain is new, it can take a few hours to work everywhere.', 'Si el dominio es nuevo, puede tardar unas horas en funcionar en todas partes.'), _('Check that this computer is connected to the internet.', 'Comprueba que este equipo tiene conexión a internet.')],
    },
    'door-refused': {
      mark: 'broken', title: _(`${host} does not answer`, `${host} no responde`), text: _('There is a computer at that address, but no web server takes the call.', 'En esa dirección hay un equipo, pero ningún servidor web contesta.'),
      todo: [_('Open the address in the browser: if it does not open there either, the site is down.', 'Abre la dirección en el navegador: si ahí tampoco se abre, el sitio está caído.'), _('If it is a test site on your computer, start it, and check the number of the port.', 'Si es un sitio de pruebas de tu equipo, arráncalo y comprueba el número del puerto.')],
    },
    'door-403': {
      mark: 'broken', title: _(`${host} does not let Crawlroad in`, `${host} no deja entrar a Crawlroad`), text: _('It answers 403 (Forbidden) to the first page. Many sites do that with every robot that they do not know.', 'Responde 403 (prohibido) a la primera página. Muchos sitios lo hacen con todos los robots que no conocen.'),
      todo: [_('Ask whoever runs the server or its protection (Cloudflare, for example) to let this name in:', 'Pide a quien lleve el servidor o su protección (Cloudflare, por ejemplo) que deje entrar a este nombre:') + ` <code class="u">${esc(C.m.settings.user_agent)}</code>`, _('If the site asks for a password, write it in the options.', 'Si el sitio pide contraseña, escríbela en las opciones.')],
      note: _('Crawlroad always says who it is and does not look for ways around a block.', 'Crawlroad siempre dice quién es y no busca la manera de saltarse un bloqueo.'),
    },
    'door-robots': {
      mark: 'blocked', title: _(`${host} asks robots not to crawl it`, `${host} pide a los robots que no lo rastreen`), text: _('Its robots.txt forbids every page, and Crawlroad obeys it. If this is the real site, search engines cannot read it either, and that is the first thing to fix.', 'Su robots.txt prohíbe todas las páginas, y Crawlroad lo respeta. Si este es el sitio de verdad, los buscadores tampoco pueden leerlo, y eso es lo primero que hay que arreglar.'),
      todo: [_('If the line is there by mistake, take it out of robots.txt.', 'Si la línea está ahí por error, quítala de robots.txt.') + ' <code>Disallow: /</code>', _('If it is your site and it is closed on purpose, a test copy for example, turn off “Obey robots.txt” in the options.', 'Si es tu sitio y está cerrado a propósito, una copia de pruebas por ejemplo, desactiva «Respetar robots.txt» en las opciones.')],
    },
  }[C.key];
  return `<div class="desk-in is-door"><div class="shut" aria-hidden="true"><svg viewBox="0 0 160 200"><path class="way" d="M60 200V96"/><path class="way" d="M22 92H98"/><g class="sign s-${said_.mark}" transform="translate(36 24) scale(3)">${SIGNS[said_.mark]}</g></svg></div><div>
    <h1 tabindex="-1">${said_.title}</h1><p class="big">${said_.text}</p>
    <h2>${_('What to try', 'Qué se puede probar')}</h2><ul class="todo">${said_.todo.map((t) => `<li>${t}</li>`).join('')}</ul>${said_.note ? `<p>${said_.note}</p>` : ''}
    <p class="row"><button type="button" class="btn is-main" data-again="${C.key}">${_('Try again', 'Probar otra vez')}</button><button type="button" class="btn" data-with-options="${esc(C.m.seed)}">${_('Change the address or the options', 'Cambiar la dirección o las opciones')}</button></p>
    ${p.e ? `<details class="exact"><summary>${_('The exact error', 'El error exacto')}</summary><pre><code>${esc(p.e)}</code></pre></details>` : ''}
    <p class="small">${_('This attempt is not kept with the crawls.', 'Este intento no se guarda con los rastreos.')} ${notYet()}</p></div></div>`;
}
