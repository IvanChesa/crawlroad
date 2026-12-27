// In place of the application, until it is here: enough to see that the server
// works. Whatever comes from a site is put as text, never as HTML.

const TEXTS = {
  en: {
    coming: 'The application is coming. This page is only here to try what is under it.',
    address: 'Address',
    most: 'At most, URLs',
    start: 'Crawl it',
    keep: 'Stop and keep it',
    throw: 'Stop and throw it away',
    kept: 'Kept crawls',
    quit: 'Close Crawlroad',
    report: 'Report',
    changes: 'What has changed',
    pages: 'pages.csv',
    delete: 'Delete',
    sure: (what) => `Move ${what} to the Recycle Bin?`,
    forever: 'Delete it for ever?',
    quitting: 'There is a crawl running. Stop it, keep what there is and close?',
    how: (p) => `${p.phase}: ${p.done} answered, ${p.queued} waiting, ${p.broken} broken, ${p.seconds} s`,
    ended: { kept: 'It has ended, and it is kept.', thrown_away: 'It was stopped, and nothing is kept.' },
    shut: (o) => `The site did not let the crawl in (${o.why}): ${o.url} ${o.error?.en ?? o.status ?? ''}`,
    totals: (c) => `${c.summary.html_pages} pages, ${c.problems.length} kinds of problem, ${Math.ceil(c.bytes / 1024)} kB`,
    closed: 'Crawlroad is closed. What is on this page can still be read.',
    lost: 'Crawlroad does not answer. Trying again.',
  },
  es: {
    coming: 'La aplicación está en camino. Esta página solo está para probar lo que hay debajo.',
    address: 'Dirección',
    most: 'Como mucho, URL',
    start: 'Rastrear',
    keep: 'Parar y guardarlo',
    throw: 'Parar y tirarlo',
    kept: 'Rastreos guardados',
    quit: 'Cerrar Crawlroad',
    report: 'Informe',
    changes: 'Qué ha cambiado',
    pages: 'pages.csv',
    delete: 'Borrar',
    sure: (what) => `¿Mover ${what} a la papelera?`,
    forever: '¿Borrarlo para siempre?',
    quitting: 'Hay un rastreo en marcha. ¿Pararlo, guardar lo que hay y cerrar?',
    how: (p) => `${p.phase}: ${p.done} respondidas, ${p.queued} en espera, ${p.broken} rotas, ${p.seconds} s`,
    ended: { kept: 'Ha terminado y está guardado.', thrown_away: 'Se paró y no se guarda nada.' },
    shut: (o) => `El sitio no dejó entrar al rastreo (${o.why}): ${o.url} ${o.error?.es ?? o.status ?? ''}`,
    totals: (c) => `${c.summary.html_pages} páginas, ${c.problems.length} tipos de problema, ${Math.ceil(c.bytes / 1024)} kB`,
    closed: 'Crawlroad está cerrado. Lo que hay en esta página se puede seguir leyendo.',
    lost: 'Crawlroad no contesta. Se vuelve a intentar.',
  },
};

const $ = (id) => document.getElementById(id);
// `localStorage.key` is a method: giving it a value keeps nothing.
const KEY = 'crawlroad-key';
const LANG = 'crawlroad-lang';
let lang = localStorage.getItem(LANG) ?? (navigator.language.startsWith('es') ? 'es' : 'en');
let key = localStorage.getItem(KEY);
let crawls = [];
let job = null;
let rows = 0;

const say = (text = '') => ($('message').textContent = text);
const told = (error) => [error.message[lang], error.detail].filter(Boolean).join(' ');

class Refused extends Error {
  constructor(error) {
    super(error.code);
    this.error = error;
  }
}

async function ask(method, path, body) {
  const used = key;
  const headers = { Authorization: `Bearer ${used ?? ''}` };
  if (body) headers['Content-Type'] = 'application/json';
  const answer = await fetch(path, { method, headers, body: body && JSON.stringify(body) });
  if (answer.ok) return answer;
  const { error } = await answer.json();
  if (error.code === 'no_key') {
    // The key is of a program that was closed. Another page may already have
    // kept the one of the program that is open now.
    const kept = localStorage.getItem(KEY);
    if (kept && kept !== used) {
      key = kept;
      return ask(method, path, body);
    }
    localStorage.removeItem(KEY);
  }
  throw new Refused(error);
}
const json = async (...args) => (await ask(...args)).json();

function translate() {
  document.documentElement.lang = lang;
  for (const it of document.querySelectorAll('[data-text]')) it.textContent = TEXTS[lang][it.dataset.text];
  $('language').textContent = lang === 'es' ? 'English' : 'Español';
  $('language').lang = lang === 'es' ? 'en' : 'es';
}

function make(tag, text, onclick) {
  const made = document.createElement(tag);
  made.textContent = text;
  if (onclick) made.addEventListener('click', () => onclick().catch(fail));
  return made;
}

function fail(error) {
  if (!(error instanceof Refused)) throw error;
  say(told(error.error));
}

async function open(crawl, file) {
  // Before asking for it: a window that opens later is one nobody asked for.
  const page = file === 'pages' ? null : window.open('about:blank');
  try {
    const { url } = await json('POST', '/api/files', { crawl, file, lang });
    if (page) page.location = url;
    else location = url;
  } catch (error) {
    page?.close();
    throw error;
  }
}

async function remove(crawl) {
  if (!confirm(TEXTS[lang].sure(crawl.folder))) return;
  try {
    await ask('DELETE', `/api/crawls/${crawl.id}`);
  } catch (error) {
    if (error.error?.code !== 'not_recycled') throw error;
    if (!confirm(`${told(error.error)}\n\n${TEXTS[lang].forever}`)) return;
    await ask('DELETE', `/api/crawls/${crawl.id}?forever=yes`);
  }
}

function list() {
  const text = TEXTS[lang];
  $('crawls').replaceChildren(
    ...crawls.map((crawl) => {
      const row = make('li', '');
      const change = crawl.change ? ` ${crawl.change.says[lang]}` : '';
      row.append(make('div', `${crawl.folder}: ${text.totals(crawl)}.${change}`));
      row.append(make('button', text.report, () => open(crawl.id, 'report')));
      if (crawl.previous) row.append(make('button', text.changes, () => open(crawl.id, 'changes')));
      row.append(make('button', text.pages, () => open(crawl.id, 'pages')));
      row.append(make('button', text.delete, () => remove(crawl)));
      return row;
    }),
  );
}

async function refresh() {
  ({ crawls } = await json('GET', '/api/crawls'));
  list();
}

const MESSAGES = {
  now(message) {
    if ($('message').textContent === TEXTS[lang].lost) say();
    if (message.job?.id !== job?.id) $('rows').replaceChildren();
    job = message.job;
    rows = job?.from ?? 0;
    $('running').hidden = !job;
    $('what').textContent = job?.address ?? '';
    return refresh();
  },
  urls(message) {
    rows = message.from + message.rows.length;
    const last = message.rows.slice(-10).map((row) => make('li', `${row.s ?? row.e?.[lang] ?? 'robots.txt'} ${row.u}`));
    $('rows').prepend(...last.reverse());
    while ($('rows').children.length > 10) $('rows').lastChild.remove();
  },
  progress(message) {
    $('how').textContent = TEXTS[lang].how(message);
    $('keep').disabled = $('throw').disabled = message.stopping || message.phase === 'end';
  },
  ended({ outcome }) {
    const text = TEXTS[lang];
    if (outcome.kind === 'shut') say(text.shut(outcome));
    else if (outcome.kind === 'failed') say(told(outcome.error));
    else say(text.ended[outcome.kind]);
  },
  crawls: () => refresh(),
};

/** One turn of the stream: true if there are more to come. */
async function listen() {
  const answer = await ask('GET', `/api/stream?job=${job?.id ?? ''}&from=${rows}`);
  const reader = answer.body.pipeThrough(new TextDecoderStream()).getReader();
  let left = '';
  for (;;) {
    const { value, done } = await reader.read();
    if (done) return true;
    const lines = (left + value).split('\n');
    left = lines.pop();
    for (const line of lines) {
      const message = JSON.parse(line);
      if (message.type === 'closing') return false;
      await MESSAGES[message.type]?.(message);
    }
  }
}

async function follow() {
  for (;;) {
    try {
      if (!(await listen())) return say(TEXTS[lang].closed);
      say();
    } catch (error) {
      if (error instanceof Refused) {
        $('desk').hidden = true;
        return fail(error);
      }
      say(TEXTS[lang].lost);
      await new Promise((done) => setTimeout(done, 2000));
    }
  }
}

async function enter() {
  const ticket = location.hash.slice(1);
  if (ticket) {
    // The first thing of all: it is not left in the address nor in the history.
    history.replaceState(null, '', location.pathname);
    ({ key } = await json('POST', '/api/enter', { ticket }));
    localStorage.setItem(KEY, key);
  }
  const about = await json('GET', '/api/about');
  $('folder').textContent = about.folder;
  $('desk').hidden = false;
  await follow();
}

$('language').addEventListener('click', () => {
  lang = lang === 'es' ? 'en' : 'es';
  localStorage.setItem(LANG, lang);
  translate();
  list();
});
$('new').addEventListener('submit', (event) => {
  event.preventDefault();
  say();
  const asked = { address: $('address').value, max_urls: Number($('most').value) || null };
  json('POST', '/api/job', asked).catch(fail);
});
for (const [id, keep] of [['keep', true], ['throw', false]]) {
  $(id).addEventListener('click', () => json('POST', '/api/job/stop', { job: job.id, keep }).catch(fail));
}
$('quit').addEventListener('click', async () => {
  try {
    await ask('POST', '/api/quit', {});
  } catch (error) {
    if (error.error?.code !== 'crawling') return fail(error);
    if (confirm(TEXTS[lang].quitting)) await ask('POST', '/api/quit', { crawl: 'keep' });
  }
});

translate();
enter().catch(fail);
