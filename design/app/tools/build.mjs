// Puts ../mockup.html together: the sources of ../src, the typefaces and the
// words of the report as they are today, and the crawls of ../data.
//
//   node design/app/tools/build.mjs
//
// No dependencies. Running it twice changes nothing.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../..');
const SRC = path.resolve(here, '../src');
const DATA = path.resolve(here, '../data');
const ASSETS = path.join(root, 'src/report/assets');
const text = (file) => fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n');
const json = (name) => JSON.parse(text(path.join(DATA, `${name}.json`)));

// ------------------------------------------------------------ typefaces
const FACES = [
  ['Barlow Condensed', 700, 'BarlowCondensed-Bold.latin.woff2'],
  ['Barlow', 500, 'Barlow-Medium.latin.woff2'],
  ['Barlow', 600, 'Barlow-SemiBold.latin.woff2'],
];
const fonts = `/* Barlow 1.408, by Jeremy Tribby, cut to Latin characters by Google Fonts.
   Copyright 2017 The Barlow Project Authors (https://github.com/jpt/barlow).
   SIL Open Font License 1.1: https://openfontlicense.org */
${FACES.map(([family, weight, file]) => `@font-face {
  font-family: "${family}"; font-weight: ${weight}; font-display: block;
  ascent-override: 79.4%; descent-override: 20.6%; line-gap-override: 0%;
  src: url(data:font/woff2;base64,${fs.readFileSync(path.join(ASSETS, 'fonts', file)).toString('base64')}) format("woff2");
}`).join('\n')}`;

// ------------------------------------------------------------ data
/** Two versions of the same thing as one, with {"§": [English, Spanish]} where they differ. */
function both(en, es) {
  if (en === es) return en;
  if (Array.isArray(en) && Array.isArray(es) && en.length === es.length) return en.map((x, i) => both(x, es[i]));
  const plain = (x) => x && typeof x === 'object' && !Array.isArray(x);
  if (plain(en) && plain(es) && Object.keys(en).join() === Object.keys(es).join()) {
    return Object.fromEntries(Object.keys(en).map((key) => [key, both(en[key], es[key])]));
  }
  return { '§': [en ?? null, es ?? null] };
}

/** The texts of the rules, once for every crawl. */
const rules = new Map();
const ruleCodes = (list, other) => list.map((rule, i) => {
  const [code, ...rest] = rule;
  if (!rules.has(code)) rules.set(code, both(rest, other[i].slice(1)));
  return code;
});

/** The crawl that was asked for in English, with the words of the one asked for in Spanish. */
function crawl(name) {
  const { en, es, files, not_run } = json(name);
  const codes = ruleCodes(en.rules, es.rules);
  if (en.pages.map((p) => p.u).join() !== es.pages.map((p) => p.u).join()) {
    // The two crawls came to the URLs in another order: put the Spanish one in the order of the English one.
    const to = new Map(en.pages.map((p, i) => [p.u, i]));
    const order = es.pages.map((p) => to.get(p.u));
    if (order.includes(undefined) || es.pages.length !== en.pages.length) throw new Error(`${name}: the two languages did not find the same URLs`);
    es.issues = es.issues.map(([r, p, detail, ...rest]) => [r, p < 0 ? p : order[p], detail.map((x) => (typeof x === 'number' ? order[x] : x)), ...rest]);
  }
  const key = ([r, p, , url], list) => `${list[r][0]} ${p} ${url ?? ''}`;
  const spanish = new Map();
  for (const row of es.issues) spanish.set(key(row, es.rules), row);
  const issues = en.issues.map((row) => both(row, spanish.get(key(row, en.rules)) ?? row));
  const byUrl = new Map(es.pages.map((p) => [p.u, p]));
  const pages = en.pages.map((p) => (p.e ? { ...p, e: both(p.e, byUrl.get(p.u).e) } : p));
  return { ...en, rules: codes, issues, pages, files, not_run };
}
function changes(name) {
  const { en, es, files } = json(`${name}.changes`);
  return { ...both({ ...en, rules: 0 }, { ...es, rules: 0 }), rules: ruleCodes(en.rules, es.rules), files };
}
const crawls = Object.fromEntries(['shop-1', 'shop-2', 'shop-3', 'ivanchesa', 'ivanchesa-clean', 'door-403', 'door-robots', 'door-refused', 'door-dns'].map((name) => [name, crawl(name)]));
const diffs = Object.fromEntries(['shop-2', 'shop-3', 'ivanchesa-clean'].map((name) => [name, changes(name)]));
const embedded = JSON.stringify({ crawls, diffs, rules: Object.fromEntries(rules) }).replace(/[<>&\u2028\u2029]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`);

// ------------------------------------------------------------ the page
/** A file of words of the report, as the value of an expression. */
const words = (lang) => text(path.join(ASSETS, `${lang}.js`)).replace(/^[\s\S]*?const TEXT = /m, '').trim().replace(/;$/, '');
const parts = {
  fonts,
  css: text(path.join(SRC, 'app.css')),
  'mockup-css': text(path.join(SRC, 'mockup.css')),
  data: embedded,
  words: `const TEXTS = {\nen: ${words('en')},\nes: ${words('es')},\n};`,
  js: ['base.js', 'crawl.js', 'shell.js', 'home.js', 'running.js', 'desk.js', 'table.js', 'sheet.js', 'since.js', 'finish.js', 'events.js'].map((file) => text(path.join(SRC, file))).join('\n'),
  'mockup-js': ['synthetic.js', 'scenes.js'].map((file) => text(path.join(SRC, file))).join('\n'),
};
const html = text(path.join(SRC, 'page.html')).replace(/<!--\{([\w-]+)\}-->|\/\*\{([\w-]+)\}\*\//g, (_, a, b) => {
  if (!(a ?? b in parts)) throw new Error(`page.html asks for ${a ?? b}`);
  return parts[a ?? b].trimEnd();
});
fs.writeFileSync(path.resolve(here, '../mockup.html'), html);
const kb = (s) => `${(Buffer.byteLength(s) / 1024).toFixed(0)} KB`;
console.log(`mockup.html: ${kb(html)}; data ${kb(embedded)}, typefaces ${kb(fonts)}`);
