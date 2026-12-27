// What the crawl report and the change report have in common. It goes before
// their own script, and after the words in TEXT.
//
// Crawled text is always escaped: titles and URLs come from other people's
// pages. Whatever goes into innerHTML passes through esc() or brk().
'use strict';

// ------------------------------------------------------------ text
const $ = (sel, el = document) => el.querySelector(sel);
const ESC = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ESC[c]);
// Words taken from the crawled site are in its language, not in the report's:
// they carry the language the page declares, so a screen reader pronounces them right.
// <bdi> keeps their writing direction from reaching the words around them.
const LANG_TAG = /^[a-z]{2,3}(-[a-z0-9]{2,8})*$/i;
const base = (tag) => tag.split('-')[0].toLowerCase();
function inLang(lang, html) {
  return `<bdi${lang && LANG_TAG.test(lang) && base(lang) !== base(TEXT.lang) ? ` lang="${esc(lang)}"` : ''}>${html}</bdi>`;
}
/** Escaped text in which `backticks` become <code>. */
const rich = (s) => esc(s).replace(/`([^`]+)`/g, '<code>$1</code>');
/** A rule title, with the tags it names set as code. */
const titleHtml = (s) => esc(s).replace(/&lt;\/?[a-z][a-z0-9]*&gt;/g, '<code>$&</code>');
/** An escaped URL that may wrap after its separators instead of in the middle of a word. */
const brk = (s) => esc(s).replace(/\/+|\?|=|&amp;/g, '$&<wbr>');
const { num } = TEXT;
/** An ISO date as text, in the time zone the crawl was run in. */
function when(iso, seconds = false) {
  const m = /^(\d{4})-(\d\d)-(\d\d)T(\d\d):(\d\d)(?::(\d\d)(?:\.\d+)?)?(Z|[+-]\d\d:\d\d)?/.exec(iso ?? '');
  if (!m) return '';
  const z = m[7];
  const zone = !z ? '' : z === 'Z' || z.slice(1) === '00:00' ? 'UTC' : `UTC${z[0]}${+z.slice(1, 3)}${z.slice(4) === '00' ? '' : ':' + z.slice(4)}`;
  return TEXT.date({ day: +m[3], month: +m[2], year: m[1], time: `${m[4]}:${m[5]}${seconds && m[6] ? `:${m[6]}` : ''}`, zone });
}

// ------------------------------------------------------------ vocabulary
const SEV = ['error', 'warning', 'notice'];
const SEV_SIGN = { error: 'broken', warning: 'warn', notice: 'note' };
// One shape per state, on a 16 by 16 grid. Used wherever a state is named.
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

// ------------------------------------------------------------ behaviour
/** A long host name is set smaller so that it stays on one line; below a floor it wraps instead. */
function fitHost() {
  const h1 = $('#m-host').parentElement;
  h1.style.fontSize = '';
  h1.style.whiteSpace = 'nowrap';
  const size = parseFloat(getComputedStyle(h1).fontSize), need = h1.scrollWidth, have = h1.clientWidth;
  h1.style.whiteSpace = '';
  if (need > have && have > 0) h1.style.fontSize = `${Math.max(34, Math.floor((size * have) / need))}px`;
}

/** Tell assistive technology. While the sheet is open the page behind it is inert, so it has its own region. */
const say = (text) => {
  const live = $('#sheet').open ? $('#sheet-live') : $('#live');
  live.textContent = '';
  requestAnimationFrame(() => { live.textContent = text; });
};

async function copy(text, button, done) {
  const label = button.textContent;
  try {
    await navigator.clipboard.writeText(text);
    button.textContent = done;
    say(done);
  } catch {
    button.textContent = TEXT.cannotCopy;
    say(TEXT.cannotCopy);
  }
  setTimeout(() => { button.textContent = label; }, 1800);
}

/** What moves the same in both reports. */
function bindCommon() {
  for (const el of document.querySelectorAll('[data-t-label]')) el.setAttribute('aria-label', TEXT.pageLabels[el.dataset.tLabel]);
  const nav = $('.secnav');
  new ResizeObserver(() => document.documentElement.style.setProperty('--nav-h', `${nav.offsetHeight}px`)).observe(nav);
  // Pressing outside the sheet closes it, also where closedby="any" is not supported yet.
  const dialog = $('#sheet');
  dialog.addEventListener('click', (e) => { if (e.target === dialog) dialog.close(); });
}
