// ------------------------------------------------------------ the sites, and a new crawl
const OPTIONS = { what: 'site', max: 10000, depth: '', only: '', skip: '', subdomains: false, speed: 'normal', at: 5, pause: 0, files: true, outside: false, robots: true, user: '', headers: '', list: '' };
let O = { ...OPTIONS };
let oops = '';

/** The settings of the next crawl in one sentence: the options can stay folded. */
function optionsSentence() {
  const n = Number(O.max) || 10000;
  const what = O.what === 'list' ? _('Only the addresses of a list', 'Solo las direcciones de una lista') : O.what === 'sitemap' ? _('Only the addresses of the sitemap', 'Solo las direcciones del sitemap') : _('The whole site', 'El sitio entero');
  const speed = O.speed === 'normal' ? _('5 requests at once', '5 peticiones a la vez') : O.speed === 'gentle' ? _('one request every half second', 'una petición cada medio segundo') : _(`${O.at} at once, ${O.pause} ms apart`, `${O.at} a la vez, cada ${O.pause} ms`);
  const also = [O.files && _('CSS, scripts and fonts', 'CSS, scripts y fuentes'), O.outside && _('links to other sites', 'enlaces a otros sitios')].filter(Boolean).join(_(' and ', ' y '));
  const extra = [O.only && _(`only what contains “${O.only}”`, `solo lo que contiene «${O.only}»`), O.skip && _(`leaving out “${O.skip}”`, `sin lo que contiene «${O.skip}»`), O.subdomains && _('with its subdomains', 'con sus subdominios'), O.depth && _(`down to ${O.depth} clicks`, `hasta ${O.depth} clics`)].filter(Boolean);
  return `${what}, ${_(`up to ${num(n)} URLs`, `hasta ${num(n)} URL`)}, ${speed}${extra.length ? `, ${extra.join(', ')}` : ''}. ${O.robots ? _('Obeys robots.txt.', 'Respeta robots.txt.') : _('Ignores robots.txt.', 'No hace caso de robots.txt.')}${also ? _(` Also checks ${also}.`, ` Comprueba también ${also}.`) : ''}`;
}
/** The same crawl for the command line. */
function command() {
  const address = V.address || 'https://example.com';
  const bits = [O.what === 'list' ? '--list urls.txt' : esc(O.user ? address.replace(/^(https?:\/\/)?/, (_all, scheme) => `${scheme ?? 'https://'}${O.user}:…@`) : address)];
  if (O.what === 'sitemap') bits.push('--sitemap-only');
  if (Number(O.max) !== 10000) bits.push(`--max-pages ${esc(O.max)}`);
  if (O.depth) bits.push(`--max-depth ${esc(O.depth)}`);
  const quoted = (s) => `"${esc(s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))}"`;
  if (O.only) bits.push(`--include ${quoted(O.only)}`);
  if (O.skip) bits.push(`--exclude ${quoted(O.skip)}`);
  if (O.subdomains) bits.push('--include-subdomains');
  if (O.speed === 'gentle') bits.push('--concurrency 1 --delay 500');
  if (O.speed === 'own') bits.push(`--concurrency ${esc(O.at)} --delay ${esc(O.pause)}`);
  if (!O.files) bits.push('--no-resources');
  if (O.outside) bits.push('--check-external');
  if (!O.robots) bits.push('--ignore-robots');
  if (O.headers) bits.push('--header @headers.txt');
  return `crawlroad ${bits.join(' ')}`;
}

function optionsHtml() {
  const check = (name, title, text) => `<label class="tickbox"><input type="checkbox" name="${name}"${O[name] ? ' checked' : ''}><span><b>${title}</b>${text ? `<small>${text}</small>` : ''}</span></label>`;
  const radio = (name, value, title, text) => `<label class="tickbox"><input type="radio" name="${name}" value="${value}"${O[name] === value ? ' checked' : ''}><span><b>${title}</b>${text ? `<small>${text}</small>` : ''}</span></label>`;
  const field = (name, title, attrs = '', hint = '') => `<label class="field"><span>${title}</span><input name="${name}" value="${esc(O[name])}" autocomplete="off" ${attrs}>${hint ? `<small>${hint}</small>` : ''}</label>`;
  return `<div class="options" id="options">
    <fieldset><legend>${_('What to crawl', 'Qué se rastrea')}</legend>
      ${radio('what', 'site', _('The whole site', 'El sitio entero'), _('From this address, following every link.', 'Desde esta dirección, siguiendo todos los enlaces.'))}
      ${radio('what', 'sitemap', _('Only the sitemap', 'Solo el sitemap'), _('What the site says it has, without following links.', 'Lo que el sitio dice que tiene, sin seguir enlaces.'))}
      ${radio('what', 'list', _('A list of addresses', 'Una lista de direcciones'), _('Paste them, one per line.', 'Pégalas, una por línea.'))}
      ${O.what === 'list' ? `<label class="field"><span class="vh">${_('Addresses, one per line', 'Direcciones, una por línea')}</span><textarea name="list" rows="4" placeholder="https://example.com/one&#10;https://example.com/two">${esc(O.list)}</textarea></label>` : ''}
      ${O.what === 'site' ? '' : `<p class="aside">${_('The checks that need the whole site do not run.', 'Las comprobaciones que necesitan el sitio entero no se hacen.')}</p>`}
    </fieldset>
    <fieldset><legend>${_('How far', 'Hasta dónde')}</legend>
      ${field('max', _('Stop at this many URLs', 'Parar al llegar a este número de URL'), 'inputmode="numeric" class="short"')}
      ${O.what === 'site' ? field('depth', _('Clicks from the start', 'Clics desde el inicio'), `inputmode="numeric" class="short" placeholder="${_('no limit', 'sin límite')}"`) : ''}
      ${field('only', _('Only addresses that contain', 'Solo direcciones que contengan'), 'placeholder="/shop/"')}
      ${field('skip', _('Leave out addresses that contain', 'Dejar fuera las que contengan'), 'placeholder="?sort="')}
      ${check('subdomains', _('Include subdomains', 'Incluir subdominios'))}
    </fieldset>
    <fieldset><legend>${_('How fast', 'A qué ritmo')}</legend>
      ${radio('speed', 'normal', _('Normal', 'Normal'), _('5 requests at once.', '5 peticiones a la vez.'))}
      ${radio('speed', 'gentle', _('Gentle', 'Suave'), _('One every half second, for a small server.', 'Una cada medio segundo, para un servidor pequeño.'))}
      ${radio('speed', 'own', _('Your own', 'A tu medida'))}
      ${O.speed === 'own' ? `<div class="pair-in">${field('at', _('At once', 'A la vez'), 'inputmode="numeric" class="short"')}${field('pause', _('Pause, in ms', 'Pausa, en ms'), 'inputmode="numeric" class="short"')}</div>` : ''}
    </fieldset>
    <fieldset><legend>${_('What else to check', 'Qué más se comprueba')}</legend>
      ${check('files', _('CSS, scripts and fonts', 'CSS, scripts y fuentes'), _('That they answer, and how they are cached.', 'Que responden, y cómo se guardan en caché.'))}
      ${check('outside', _('Links to other sites', 'Enlaces a otros sitios'), _('One request to each, to see that it answers.', 'Una petición a cada uno, para ver que responde.'))}
      ${check('robots', _('Obey robots.txt', 'Respetar robots.txt'), _('Turn it off only on your own site.', 'Desactívalo solo en tu propio sitio.'))}
    </fieldset>
    <fieldset><legend>${_('A site that is not public', 'Un sitio que no es público')}</legend>
      ${field('user', _('User name', 'Usuario'), 'spellcheck="false"')}
      <label class="field"><span>${_('Password', 'Contraseña')}</span><input type="password" name="pass" autocomplete="off"></label>
      <label class="field"><span>${_('Headers, one per line', 'Cabeceras, una por línea')}</span><textarea name="headers" rows="2" spellcheck="false" placeholder="X-Preview: …">${esc(O.headers)}</textarea></label>
      <p class="aside">${_('Sent only to this site and never written to the disk: the next crawl asks for them again.', 'Se envían solo a este sitio y nunca se escriben en el disco: el siguiente rastreo los vuelve a pedir.')}</p>
    </fieldset>
    <fieldset><legend>${_('For this site, in a file', 'Para este sitio, en un archivo')}</legend>
      <p>${_('Limits of the checks, checks turned off, fields to extract, exact patterns and how Crawlroad identifies itself are in', 'Los límites de las comprobaciones, las que están apagadas, los campos que se extraen, los patrones exactos y cómo se identifica Crawlroad están en')} <code>crawlroad.toml</code>. ${_('Every crawl of the site uses it.', 'Lo usan todos los rastreos del sitio.')}</p>
      <p><button type="button" class="btn" data-mock="${_('crawlroad.toml would open in the text editor of the computer', 'crawlroad.toml se abriría en el editor de texto del equipo')}">${_('Open the file', 'Abrir el archivo')}</button> ${notYet()}</p>
    </fieldset>
    <div class="same"><p>${_('The same on the command line:', 'Lo mismo en la línea de comandos:')}</p><pre id="command"><code>${command()}</code></pre></div>
  </div>`;
}

function homeHtml() {
  const first = V.first || !KEPT.length;
  return `<main class="home" id="desk" tabindex="-1">
    <section class="start${V.options ? ' is-wide' : ''}" aria-labelledby="start-h">
      <form id="start" novalidate>
        <h1 id="start-h" tabindex="-1">${_('Which site?', '¿Qué sitio?')}</h1>
        <div class="address${oops ? ' is-wrong' : ''}">
          <label class="vh" for="address">${_('Address of the site', 'Dirección del sitio')}</label>
          <input id="address" name="address" type="text" inputmode="url" autocomplete="url" autocapitalize="none" spellcheck="false" placeholder="example.com" value="${esc(V.address)}" aria-describedby="oops summary"${oops ? ' aria-invalid="true"' : ''}>
          <button class="btn is-main">${_('Crawl it', 'Rastrear')}</button>
        </div>
        <p class="oops" id="oops">${oops}</p>
        <p class="summary"><span id="summary">${esc(optionsSentence())}</span> <button type="button" class="linkbtn" data-options aria-expanded="${V.options}" aria-controls="options">${V.options ? _('Fold the options', 'Plegar las opciones') : _('Change this', 'Cambiar esto')}</button></p>
        ${V.options ? optionsHtml() : '<div id="options" hidden></div>'}
      </form>
    </section>
    ${first ? firstHtml() : sitesHtml()}
  </main>`;
}

/** Before the first crawl: the road ahead, dashed, because nobody has driven it yet. */
const firstHtml = () => `<section class="ahead" aria-labelledby="ahead-h"><h2 id="ahead-h">${_('What will happen', 'Qué va a pasar')}</h2>
  <ol class="boxes ahead-road">${[
    [DRAW.start, _('It asks for the pages, one by one', 'Pide las páginas, una a una'), _('It reads robots.txt and the sitemap, and then follows every link. You watch it happen, and you can stop it.', 'Lee robots.txt y el sitemap, y después sigue todos los enlaces. Lo ves mientras pasa, y puedes pararlo.')],
    [DRAW.side('broken'), _('It runs 68 checks', 'Hace 68 comprobaciones'), _('Broken links, titles, redirects, what search engines can index. Each problem says what it means, why it matters and how to fix it.', 'Enlaces rotos, títulos, redirecciones, lo que los buscadores pueden indexar. Cada problema dice qué significa, por qué importa y cómo se arregla.')],
    [DRAW.fork, _('Next time, it says what changed', 'La próxima vez, dice qué ha cambiado'), _('Crawl the site again after the fixes: what was solved and what is new.', 'Rastrea el sitio otra vez después de los arreglos: qué se ha resuelto y qué es nuevo.')],
    [DRAW.end, _('You hand over a report', 'Entregas un informe'), _('One file that opens anywhere, in English or in Spanish, and the data for a spreadsheet.', 'Un solo archivo que se abre en cualquier sitio, en español o en inglés, y los datos para una hoja de cálculo.')],
  ].map(([draw, title, text], i) => `<li class="box is-ahead${i ? '' : ' is-first'}${i === 3 ? ' is-last' : ''}"><span class="box-d">${draw}</span><span class="box-t"><b>${title}</b><small>${text}</small></span></li>`).join('')}</ol>
  <p class="stays">${_('Everything stays on this computer, in', 'Todo se queda en este equipo, en')} <code>C:\\Users\\you\\Crawlroad</code>. ${_('Crawlroad has no accounts and sends nothing to anybody: it only talks to the site that you crawl.', 'Crawlroad no tiene cuentas y no envía nada a nadie: solo habla con el sitio que rastreas.')}</p>
  <p class="stays">${addButton()}</p></section>`;
const addButton = () => `<button type="button" class="btn" data-mock="${_('you would choose a crawl.json', 'elegirías un crawl.json')}">${_('Add a crawl made on the command line', 'Añadir un rastreo de la línea de comandos')}</button> ${notYet()}`;

// ------------------------------------------------------------ the sites
let siteQ = '', siteSort = 'last';
const openSites = new Set(['localhost:4341']);

/** The sites with their crawls. In the mockup, a few of them can be made up, to see a long list. */
function sites() {
  const by = new Map();
  for (const k of KEPT) {
    const { host } = new URL(rawOf(k.key).seed);
    if (!by.has(host)) by.set(host, { host, crawls: [] });
    by.get(host).crawls.push(k);
  }
  const out = [...by.values()].map((s) => {
    const m = rawOf(s.crawls[0].key), D = sinceOf(s.crawls[0].key);
    return { ...s, key: s.crawls[0].key, started: m.started, sum: m.summary, cut: m.truncated || m.interrupted, says: D?.says, seen: ticksOf(s.crawls[0].key).size };
  });
  return V.many ? [...out, ...madeUpSites()] : out;
}

function sitesHtml() {
  const all = sites(), many = all.length > 8;
  const list = all.filter((s) => s.host.includes(siteQ.trim().toLowerCase()))
    .sort((a, b) => (siteSort === 'errors' ? b.sum.errors - a.sum.errors : siteSort === 'name' ? (a.host < b.host ? -1 : 1) : a.started < b.started ? 1 : -1));
  const total = all.reduce((n, s) => n + s.crawls.length, 0);
  return `<section class="sites" aria-labelledby="sites-h">
    <div class="sites-head"><h2 id="sites-h">${_('Your sites', 'Tus sitios')}</h2><p>${count(all.length, _('site', 'sitio'), _('sites', 'sitios'))}, ${count(total, _('crawl', 'rastreo'), _('crawls', 'rastreos'))}</p>
      ${many ? `<label class="field"><span>${T.pageHtml.search}</span><input type="search" id="site-q" value="${esc(siteQ)}" autocomplete="off"></label><label class="field"><span>${_('Order', 'Orden')}</span><select id="site-sort">${[['last', _('Last crawled first', 'Los últimos rastreados')], ['errors', _('Most errors first', 'Los que tienen más errores')], ['name', _('By name', 'Por nombre')]].map(([v, l]) => `<option value="${v}"${v === siteSort ? ' selected' : ''}>${l}</option>`).join('')}</select></label>` : ''}
    </div>
    ${V.many ? `<p class="flag">${_('The first two sites are real crawls. The rest are made up, to see a long list, and do not open.', 'Los dos primeros sitios son rastreos de verdad. El resto son inventados, para ver una lista larga, y no se abren.')}</p>` : ''}
    <ol class="site-list" id="site-list">${jobRow()}${list.map(siteRow).join('') || `<li class="site-none">${_('No site has that name.', 'Ningún sitio se llama así.')}</li>`}</ol>
    <p class="stays">${addButton()}</p>
  </section>`;
}

const tally = (s) => `<span class="tally">${SEV.map((sev) => { const n = s[`${sev}s`]; return `<span class="${n ? '' : 'is-zero'}">${sign(SEV_SIGN[sev])}<b>${num(n)}</b><span class="vh"> ${T.severity[sev].noun(n)}</span></span>`; }).join('')}</span>`;
function siteRow(s) {
  const open = openSites.has(s.host) && !s.madeUp, id = `crawls-${s.host.replace(/\W/g, '-')}`;
  const found = s.madeUp ? 20 : crawlOf(s.key).found.length;
  const seenWords = !s.madeUp && found ? _(`${num(s.seen)} of ${num(found)} problems looked at`, `${num(s.seen)} de ${num(found)} problemas vistos`) : '';
  return `<li class="site${open ? ' is-open' : ''}">
    <div class="site-row">
      <div class="site-road ${!found || s.seen >= found ? 'is-seen' : 'is-ahead'}" aria-hidden="true"></div>
      <div class="site-t"><h3><button type="button" class="site-name"${s.madeUp ? ` data-mock="${_('made-up site', 'sitio inventado')}"` : ` data-open="${s.key}"`}>${esc(s.host)}</button></h3>
        <p>${esc(cap(when(s.started)))}, ${urls(s.sum.internal_urls)}${s.cut ? _(', cut short', ', a medias') : ''}${s.says ? `. ${esc(s.says)}` : ''}</p>${seenWords ? `<p class="seen">${seenWords}</p>` : ''}</div>
      ${tally(s.sum)}
      <div class="site-do"><button type="button" class="btn" ${s.madeUp ? `data-mock="${_('made-up site', 'sitio inventado')}"` : `data-again="${s.key}"`} aria-label="${_('Crawl', 'Rastrear')} ${esc(s.host)} ${_('again', 'otra vez')}">${_('Crawl again', 'Rastrear otra vez')}</button>
        <button type="button" class="btn is-fold" ${s.madeUp ? `data-mock="${_('made-up site', 'sitio inventado')}"` : `data-fold="${esc(s.host)}"`} aria-expanded="${open}" aria-controls="${id}">${count(s.crawls.length, _('crawl', 'rastreo'), _('crawls', 'rastreos'))}${icon('down')}</button></div>
    </div>
    <div id="${id}" class="site-crawls"${open ? '' : ' hidden'}>${open ? crawlsTable(s) : ''}</div></li>`;
}
const crawlsTable = (s) => `<table class="crawls"><caption class="vh">${_('Crawls of', 'Rastreos de')} ${esc(s.host)}</caption><thead><tr><th scope="col">${_('Crawl', 'Rastreo')}</th><th scope="col" class="num">${_('URLs', 'URL')}</th><th scope="col">${_('Problems', 'Problemas')}</th><th scope="col" class="num wide">${_('Took', 'Duró')}</th><th scope="col" class="num wide">${_('On the disk', 'En el disco')}</th><th scope="col"><span class="vh">${_('Actions', 'Acciones')}</span></th></tr></thead><tbody>${s.crawls.map((k) => {
  const m = rawOf(k.key), name = cap(when(m.started));
  return `<tr><th scope="row"><button type="button" class="url" data-open="${k.key}">${esc(name)}</button><span class="sub">${m.truncated ? _(`Stopped at its limit of ${num(m.settings.max_pages)}.`, `Paró en su límite de ${num(m.settings.max_pages)}.`) : m.interrupted ? _('Stopped by hand.', 'Detenido a mano.') : ''} ${k.note ? esc(_(...k.note)) : ''} <button type="button" class="linkbtn" data-note="${k.key}" aria-label="${k.note ? _('Change the note of', 'Cambiar la nota de') : _('Add a note to', 'Añadir una nota a')} ${esc(name)}">${k.note ? _('Change', 'Cambiar') : _('Add a note', 'Añadir una nota')}</button> ${notYet()}</span></th>
    <td class="num">${num(m.summary.internal_urls)}<span class="unit"> ${_('URLs', 'URL')}</span></td><td>${tally(m.summary)}</td><td class="num wide">${T.duration(m.duration)}</td><td class="num wide">${T.bytes(sizeOf(k.key))}</td>
    <td class="row-do">${k.since ? `<button type="button" class="btn is-small" data-since="${k.key}" aria-label="${_('What changed in', 'Qué cambió en')} ${esc(name)}">${_('What changed', 'Qué cambió')}</button>` : ''}<button type="button" class="btn is-small" data-delete="${k.key}" aria-label="${_('Delete', 'Borrar')} ${esc(name)}">${_('Delete', 'Borrar')}</button></td></tr>`;
}).join('')}</tbody></table>`;

function askNote(key) {
  const k = keptOf(key);
  ask(`${lead(_('A note for this crawl', 'Una nota para este rastreo'), esc(crawlName({ key })))}
    <label class="field"><span>${_('So that you recognise it later', 'Para reconocerlo más adelante')}</span><input id="note-in" maxlength="60" value="${k.note ? esc(_(...k.note)) : ''}" placeholder="${_('Before the redesign', 'Antes del rediseño')}" autofocus></label>
    <p class="ask-do"><button class="btn" value="" formnovalidate type="button" data-close-ask>${_('Leave it as it was', 'Dejarlo como estaba')}</button><button class="btn is-main" value="yes">${_('Save the note', 'Guardar la nota')}</button></p>`, (answer) => {
    if (answer !== 'yes') return;
    const text = $('#note-in').value.trim();
    if (text) k.note = [text, text]; else delete k.note;
    render();
    $(`[data-note="${key}"]`)?.focus();
  });
}

function homeReady() {
  const q = $('#site-q');
  q?.addEventListener('input', () => { siteQ = q.value; redrawSites(); });
  $('#site-sort')?.addEventListener('change', (e) => { siteSort = e.target.value; redrawSites(); });
}
function redrawSites() {
  const at = document.activeElement?.id, caret = $('#site-q')?.selectionStart;
  $('.sites').outerHTML = sitesHtml();
  homeReady();
  if (at) { const el = document.getElementById(at); el?.focus(); if (at === 'site-q') el.setSelectionRange(caret, caret); }
}

// ------------------------------------------------------------ the address
/** The same rules as the program: https:// is added, and only web addresses are taken. */
function readAddress(text) {
  const raw = text.trim();
  if (!raw) return { why: _('Write the address of a site, like example.com.', 'Escribe la dirección de un sitio, como example.com.') };
  const full = /^[a-z][a-z0-9+.-]*:\/\//i.test(raw) ? raw : /^localhost(:|\/|$)|^127\./.test(raw) ? `http://${raw}` : `https://${raw}`;
  let url;
  try { url = new URL(full); } catch { url = null; }
  if (url && !/^https?:$/.test(url.protocol)) return { why: _(`Crawlroad reads web sites. The address has to start with https:// or http://, not with ${url.protocol}//.`, `Crawlroad lee sitios web. La dirección tiene que empezar por https:// o http://, no por ${url.protocol}//.`) };
  if (!url || /\s/.test(raw) || !/^[^.]+(\.[^.]+)+$|^localhost$|^\[/.test(url.hostname)) return { why: _(`“${raw}” is not the address of a site. It should look like example.com or https://example.com/shop/.`, `«${raw}» no es la dirección de un sitio. Debería ser como example.com o https://example.com/tienda/.`) };
  return { url };
}
const REPLAYS = { 'ivanchesa.com': 'ivanchesa', 'www.ivanchesa.com': 'ivanchesa', 'localhost:4341': 'shop-3', 'localhost:4342': 'door-403', 'localhost:4343': 'door-robots', 'localhost:4344': 'door-refused', 'ivanchesa.invalid': 'door-dns', 'shop.example': 'large' };
function submitAddress() {
  V.address = $('#address').value;
  const { url, why } = readAddress(V.address);
  oops = why ? esc(why) : '';
  if (why) { render(); $('#address').focus(); $('#address').select(); return say(why); }
  let key = REPLAYS[url.host];
  if (!key) return toast(_('In this mockup only the crawls that were made for it can run: ivanchesa.com, localhost:4341 (a test shop) or shop.example (a made-up shop of 10,000 URLs).', 'En esta maqueta solo se pueden repetir los rastreos hechos para ella: ivanchesa.com, localhost:4341 (una tienda de pruebas) o shop.example (una tienda inventada de 10.000 URL).'), true);
  if (key === 'shop-3' && Number(O.max) <= 150) key = 'shop-2';
  V.address = '';
  startCrawl(key);
}
