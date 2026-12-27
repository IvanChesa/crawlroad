// MOCKUP ONLY: the bar for reviewing it, with every screen and every state one press away.
(() => {
const open = (key, box_ = 'map', side = 'desk') => go({ screen: 'crawl', key, box: box_, side, closed: false }, { focus: false });
const home = (over = {}) => go({ screen: 'home', key: null, first: false, many: false, options: false, closed: false, address: '', ...over }, { focus: false });
/** Put a crawl that is running at a moment of it. */
const runTo = (key, share) => { startCrawl(key); const m = JOB.C.m; JOB.at -= (m.duration * 1000 * share) / JOB.speed; clearTimeout(JOB.timer); beat(); };
const kept = [...KEPT];
const keep = (...keys) => { KEPT.splice(0, KEPT.length, ...kept.filter((k) => keys.includes(k.key))); };
const large = () => { models.large ??= synthetic(10000); if (!keptOf('large')) KEPT.push({ key: 'large' }); };

const SCENES = [
  [['Screens', 'Pantallas'], [
    ['first', ['The first time', 'La primera vez'], () => { keep(); home({ first: true }); }],
    ['home', ['The sites and their crawls', 'Los sitios y sus rastreos'], () => home()],
    ['options', ['New crawl, with the options open', 'Rastreo nuevo, con las opciones abiertas'], () => home({ options: true, address: 'localhost:4341' })],
    ['running', ['A crawl running', 'Un rastreo en marcha'], () => { keep('shop-2', 'shop-1', 'ivanchesa-clean', 'ivanchesa'); startCrawl('shop-3'); }],
    ['crawl', ['The crawl, when it ends', 'El rastreo, al terminar'], () => open('shop-3')],
    ['problem', ['A problem', 'Un problema'], () => { const { found } = crawlOf('shop-3'), at = found.findIndex((r) => r.code === 'missing-description'); for (const r of found.slice(0, at)) ticksOf('shop-3').add(r.code); open('shop-3', ruleId(found[at])); }],
    ['urls', ['All the URLs', 'Todas las URL'], () => { resetFilters(); open('shop-3', 'urls'); }],
    ['sheet', ['The sheet of a URL', 'La ficha de una URL'], () => { open('shop-3', ruleId(crawlOf('shop-3').found[0])); const r = crawlOf('shop-3').found[0]; openSheet(r.pages[0], `rule:${r.code}`); }],
    ['since', ['What has changed', 'Qué ha cambiado'], () => open('shop-3', 'since')],
    ['finish', ['Handing it over', 'Entregarlo'], () => open('shop-3', 'finish')],
  ]],
  [['States', 'Estados'], [
    ['typo', ['An address with a mistake', 'Una dirección con un error'], () => { home({ address: 'cadence cycles' }); submitAddress(); }],
    ['no-site', ['A domain that does not exist', 'Un dominio que no existe'], () => open('door-dns')],
    ['no-answer', ['A site that does not answer', 'Un sitio que no responde'], () => open('door-refused')],
    ['forbidden', ['A site that blocks the crawl', 'Un sitio que bloquea el rastreo'], () => open('door-403')],
    ['robots', ['A site closed by robots.txt', 'Un sitio cerrado por robots.txt'], () => open('door-robots')],
    ['clean', ['A crawl with no problems', 'Un rastreo sin problemas'], () => open('ivanchesa-clean')],
    ['limit', ['It hit the limit of URLs', 'Llegó al límite de URL'], () => open('shop-2')],
    ['stop', ['Stopping a crawl', 'Parar un rastreo'], () => { runTo('shop-3', 0.45); askStop(); }],
    ['stopped', ['A crawl that was stopped', 'Un rastreo detenido'], () => { runTo('shop-3', 0.45); stopNow(); }],
    ['elsewhere', ['One runs, looking at another', 'Uno en marcha, mirando otro'], () => { large(); runTo('large', 0.1); go({ screen: 'crawl', key: 'ivanchesa', box: 'map', side: 'desk' }, { focus: false }); }],
    ['closed', ['The program was closed', 'El programa se cerró'], () => { open('shop-3', ruleId(crawlOf('shop-3').found[0])); Object.assign(V, { closed: true, lost: false }); render(); }],
    ['delete', ['Deleting a crawl', 'Borrar un rastreo'], () => { home(); askDelete('shop-2'); }],
    ['app-settings', ['Settings', 'Ajustes'], () => { home(); settings(); }],
  ]],
  [['Large, with made-up data', 'Grande, con datos inventados'], [
    ['many', ['An agency with 26 sites', 'Una agencia con 26 sitios'], () => { openSites.clear(); home({ many: true }); }],
    ['hour', ['A crawl of an hour', 'Un rastreo de una hora'], () => { large(); KEPT.splice(KEPT.indexOf(keptOf('large')), 1); startCrawl('large'); }],
    ['large', ['A crawl of 10,000 URLs', 'Un rastreo de 10.000 URL'], () => { large(); open('large'); }],
    ['large-urls', ['Its table', 'Su tabla'], () => { large(); resetFilters(); open('large', 'urls'); }],
  ]],
  [['The other way of organising it', 'La otra manera de organizarlo'], [
    ['other', ['The map is the desk', 'El mapa es la mesa'], () => { M.C = null; go({ screen: 'other', key: 'shop-3', closed: false }, { focus: false }); setHighlight(`r:${crawlOf('shop-3').found.find((r) => r.code === 'missing-description')?.code ?? crawlOf('shop-3').found[3].code}`); $('[aria-pressed="true"].layer') ?? $$('.layer').find((b) => `r:${b.dataset.layer}` === M.hlKey)?.setAttribute('aria-pressed', 'true'); }],
  ]],
];
const flat = SCENES.flatMap(([, list]) => list);
let now = 'home';

function bar() {
  const themes = [['', _('Like the system', 'Como el sistema')], ['light', _('Light', 'Claro')], ['dark', _('Dark', 'Oscuro')]], theme = document.documentElement.dataset.theme ?? '';
  $('#review').innerHTML = `<p><b>${_('Mockup', 'Maqueta')}</b><span> ${_('This bar is not part of it.', 'Esta barra no forma parte de ella.')}</span></p>
    <label>${_('Go to', 'Ir a')} <select id="rv-scene">${SCENES.map(([title, list]) => `<optgroup label="${_(...title)}">${list.map(([key, words]) => `<option value="${key}"${key === now ? ' selected' : ''}>${_(...words)}</option>`).join('')}</optgroup>`).join('')}</select></label>
    <label>${_('Language', 'Idioma')} <select id="rv-lang"><option value="en">English</option><option value="es"${LANG === 'es' ? ' selected' : ''}>Español</option></select></label>
    <label>${_('Appearance', 'Aspecto')} <select id="rv-theme">${themes.map(([v, l]) => `<option value="${v}"${v === theme ? ' selected' : ''}>${l}</option>`).join('')}</select></label>
    <label class="rv-check"><input type="checkbox" id="rv-ny"${document.body.classList.contains('no-ny') ? '' : ' checked'}> ${_('Mark what the program cannot do yet', 'Marcar lo que el programa aún no hace')}</label>`;
}
function scene(key) {
  const [, , play] = flat.find(([k]) => k === key) ?? flat.find(([k]) => k === 'home');
  now = key;
  if (JOB) { clearTimeout(JOB.timer); JOB = null; }
  WAITING = null; oops = ''; O = { ...OPTIONS }; siteQ = ''; siteSort = 'last'; reportLang = null; picked = null; M.C = null; M.lens = 'response'; openLegs.clear(); openSites.clear(); openSites.add('localhost:4341');
  for (const id in TICKS) delete TICKS[id];
  for (const k of kept) if (!k.since && DATA.diffs[k.key]) k.since = k.key === 'ivanchesa-clean' ? 'ivanchesa' : 'shop-1';
  KEPT.splice(0, KEPT.length, ...kept);
  if ($('#ask').open) { $('#ask').onclose = null; $('#ask').close(); }
  $('#toast').hidden = true;
  Object.assign(V, { closed: false, lost: false, many: false, first: false, options: false, address: '' });
  play();
  bar();
}
globalThis.madeUpSites = () => {
  const names = ['aurora-dental', 'bodega-sotillo', 'casa-rural-el-pinar', 'cerrajeros-24h', 'clinica-norte', 'deportes-ribera', 'electro-hogar', 'farmacia-plaza', 'floristeria-iris', 'forja-lasaosa', 'gestoria-ebro', 'hotel-miralpeix', 'joyeria-alba', 'libreria-anonima', 'muebles-castro', 'notaria-centro', 'optica-vision', 'panaderia-moderna', 'reformas-arco', 'seguros-pirineo', 'talleres-monzon', 'viajes-cierzo', 'yoga-sala', 'zapateria-luna'];
  return names.map((name, i) => {
    const day = String(26 - Math.floor(i * 0.9)).padStart(2, '0'), n = 38 + ((i * 197) % 1900);
    return { host: `${name}.example`, madeUp: true, key: name, crawls: Array(1 + (i % 5)).fill(0), started: `2026-12-${day}T${String(9 + (i % 9)).padStart(2, '0')}:${String((i * 7) % 60).padStart(2, '0')}:00+01:00`, cut: false, seen: 0, sum: { internal_urls: n, errors: (i * 13) % 47, warnings: (i * 29) % 160, notices: (i * 41) % 220 } };
  });
};

$('#review').addEventListener('change', (e) => {
  if (e.target.id === 'rv-scene') { scene(e.target.value); try { history.replaceState({ ...V }, '', `#${e.target.value}`); } catch { /* the address stays as it was */ } $('#rv-scene').focus(); }
  if (e.target.id === 'rv-lang') { setLang(e.target.value); bar(); $('#rv-lang').focus(); }
  if (e.target.id === 'rv-theme') setTheme(e.target.value);
  if (e.target.id === 'rv-ny') document.body.classList.toggle('no-ny', !e.target.checked);
});
// The language chosen in the settings of the application, also in this bar.
document.addEventListener('change', (e) => { if (['lang', 'theme'].includes(e.target.name)) bar(); });

/** A scene by its name in the address (#running), and with more of them, key=value (#scene=urls&lang=es&theme=dark). */
function read() {
  const hash = decodeURIComponent(location.hash.slice(1)), q = new URLSearchParams(hash.includes('=') ? hash : { scene: hash });
  if (['en', 'es'].includes(q.get('lang'))) { LANG = q.get('lang'); T = TEXTS[LANG]; }
  if (q.has('theme')) setTheme(q.get('theme'));
  if (q.get('marks') === 'no') document.body.classList.add('no-ny');
  return flat.some(([k]) => k === q.get('scene')) ? q.get('scene') : null;
}
addEventListener('hashchange', () => { const to = read(); if (to) scene(to); });
scene(read() ?? 'home');
document.fonts?.ready.then(() => { if ($('#roadbook')) layoutMap(true); });
Object.assign(globalThis, { mockupScene: scene, mockupState: { V, F, G, M, S, KEPT, get JOB() { return JOB; } } });
})();
