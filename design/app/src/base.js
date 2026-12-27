// The application, as a mockup: plain JavaScript that draws from embedded crawls.
// The real one will be Angular against the local server; README.md says what each
// screen asks for. Nothing here goes to the network.
//
// Crawled text is always escaped: whatever goes into innerHTML passes through
// esc(), said(), brk() or detailHtml().
'use strict';

const $ = (sel, el = document) => el.querySelector(sel);
const $$ = (sel, el = document) => [...el.querySelectorAll(sel)];

// ------------------------------------------------------------ language
// The words come from the report. The application calls a problem a problem, everywhere.
Object.assign(TEXTS.en.sheet, { withFinding: 'with this problem', findings: (n) => `${n === 1 ? '1 problem' : `${n} problems`} on this URL`, seeAll: (n) => `See all ${n.toLocaleString('en')} URLs with this problem` });
Object.assign(TEXTS.es.sheet, { withFinding: 'con este problema', findings: (n) => `${n === 1 ? '1 problema' : `${n} problemas`} en esta URL`, seeAll: (n) => `Ver las ${n.toLocaleString('es')} URL con este problema` });
TEXTS.en.pageHtml.issues = TEXTS.en.columns.issues.label = 'Problems';
TEXTS.es.pageHtml.issues = TEXTS.es.columns.issues.label = 'Problemas';
TEXTS.es.issueFilter.none = 'Sin problemas';
TEXTS.en.onlyRule = (n, title) => `Only the ${n === 1 ? 'URL' : `${n.toLocaleString('en')} URLs`} with this problem: ${title}.`;
TEXTS.es.onlyRule = (n, title) => `Solo ${n === 1 ? 'la URL' : `las ${n.toLocaleString('es')} URL`} con este problema: ${title}.`;
let LANG = 'en', T = TEXTS.en;
/** The words of the application, side by side: English, Spanish. */
const _ = (en, es) => (LANG === 'es' ? es : en);
/** Data that comes in both languages is {"§": [English, Spanish]} where they differ. */
function local(x) {
  if (Array.isArray(x)) return x.map(local);
  if (x && typeof x === 'object') return '§' in x ? x['§'][LANG === 'es' ? 1 : 0] : Object.fromEntries(Object.entries(x).map(([k, v]) => [k, local(v)]));
  return x;
}

// ------------------------------------------------------------ text
const ESC = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ESC[c]);
const LANG_TAG = /^[a-z]{2,3}(-[a-z0-9]{2,8})*$/i;
const baseTag = (tag) => tag.split('-')[0].toLowerCase();
/** Words of the crawled site, in the language that the page declares. */
const inLang = (lang, html) => `<bdi${lang && LANG_TAG.test(lang) && baseTag(lang) !== LANG ? ` lang="${esc(lang)}"` : ''}>${html}</bdi>`;
const said = (page, text) => inLang(page?.h?.lang, esc(text));
/** Escaped text in which `backticks` become <code>. */
const rich = (s) => esc(s).replace(/`([^`]+)`/g, '<code>$1</code>');
const titleHtml = (s) => esc(s).replace(/&lt;\/?[a-z][a-z0-9]*&gt;/g, '<code>$&</code>');
/** An escaped URL that may wrap after its separators instead of in the middle of a word. */
const brk = (s) => esc(s).replace(/(?!^)(\/+|\?|=|&amp;)/g, '$&<wbr>');
const num = (n) => T.num(n);
const count = (n, one, many) => `${num(n)} ${n === 1 ? one : many}`;
const urls = (n) => T.urls(n);

/** The parts of an ISO date, in the time zone in which the crawl ran. */
const clock = (iso) => { const m = /^(\d{4})-(\d\d)-(\d\d)T(\d\d):(\d\d)/.exec(iso); return { year: m[1], month: +m[2], day: +m[3], time: `${m[4]}:${m[5]}` }; };
const MONTHS = { en: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'], es: ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sept', 'oct', 'nov', 'dic'] };
const TODAY = '2026-12-27';
/** "today, 19:12" or "23 Dec 2026, 12:00" */
function when(iso) {
  const c = clock(iso);
  if (iso.slice(0, 10) === TODAY) return `${_('today', 'hoy')}, ${c.time}`;
  return `${c.day} ${MONTHS[LANG][c.month - 1]} ${c.year}, ${c.time}`;
}
const cap = (s) => s[0].toUpperCase() + s.slice(1);

// ------------------------------------------------------------ the signs
const SEV = ['error', 'warning', 'notice'];
const SEV_KEY = { error: 'err', warning: 'warn', notice: 'note' };
const SEV_SIGN = { error: 'broken', warning: 'warn', notice: 'note' };
// One shape per state, on a 16 by 16 grid: the same as in the reports.
const SIGNS = {
  ok: '<rect x="3.5" y="3.5" width="9" height="9"/>',
  file: '<rect x="5.5" y="5.5" width="5" height="5"/>',
  note: '<rect x="4.2" y="4.2" width="7.6" height="7.6"/>',
  redirect: '<path d="M3.6 2.6 13.6 8 3.6 13.4Z"/>',
  warn: '<path d="M8 2.2 14.4 13.4H1.6Z"/>',
  broken: '<path d="M3.2 3.2 12.8 12.8M12.8 3.2 3.2 12.8"/>',
  blocked: '<circle cx="8" cy="8" r="5.4"/><path d="M4.9 8H11.1"/>',
};
const sign = (kind) => `<svg class="sign s-${kind}" viewBox="0 0 16 16" aria-hidden="true" focusable="false">${SIGNS[kind]}</svg>`;
// The few drawings of the application itself. They are ink: colour is for the state of a URL.
const ICONS = {
  tick: '<path d="M2.5 8.5 6.2 12.2 13.5 4"/>',
  down: '<path d="M3.5 6 8 10.5 12.5 6"/>',
  right: '<path d="M6 3.5 10.5 8 6 12.5"/>',
  left: '<path d="M10 3.5 5.5 8 10 12.5"/>',
};
const icon = (kind) => `<svg class="icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">${ICONS[kind]}</svg>`;
/** What the program cannot do today. The mark belongs to the mockup and the review bar can hide it. */
const notYet = () => `<span class="ny">${_('not yet', 'aún no')}</span>`;

// ------------------------------------------------------------ telling people
const say = (text) => {
  const live = $('#sheet').open && $('#sheet').matches(':modal') ? $('#sheet-live') ?? $('#live') : $('#live');
  live.textContent = '';
  requestAnimationFrame(() => { live.textContent = text; });
};
let toastTimer = 0;
/** A short confirmation that goes away. `mock` says that it is the mockup who speaks, and not the application. */
function toast(text, mock) {
  const box = $('#toast');
  box.className = `toast${mock ? ' is-mock' : ''}`;
  box.innerHTML = `<p>${esc(text)}</p>`;
  box.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { box.hidden = true; }, 6000);
  say(text);
}
async function copy(text, done) {
  try { await navigator.clipboard.writeText(text); toast(done); } catch { toast(T.cannotCopy); }
}
const store = {
  get(key) { try { return localStorage.getItem(`crawlroad-mockup-${key}`); } catch { return null; } },
  set(key, value) { try { localStorage.setItem(`crawlroad-mockup-${key}`, value); } catch { /* not kept: nothing depends on it */ } },
};
const calm = matchMedia('(prefers-reduced-motion: reduce)');
