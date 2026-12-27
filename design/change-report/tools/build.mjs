// Writes into ../mockup.html what is not written by hand: the typefaces, the
// style of the crawl report as it is today and the three comparisons made
// from the crawls in ../data.
//
//   node design/change-report/tools/build.mjs
//
// No dependencies. Running it twice changes nothing.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { compare } from './compare.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../..');
const MOCKUP = path.resolve(here, '../mockup.html');
const ASSETS = path.join(root, 'src/report/assets');
const DATA = path.resolve(here, '../data');

const FACES = [
  ['Barlow Condensed', 700, 'BarlowCondensed-Bold.latin.woff2'],
  ['Barlow', 500, 'Barlow-Medium.latin.woff2'],
  ['Barlow', 600, 'Barlow-SemiBold.latin.woff2'],
];
const NOTICE = `/* Barlow 1.408, by Jeremy Tribby, cut to Latin characters by Google Fonts.
   Copyright 2017 The Barlow Project Authors (https://github.com/jpt/barlow).
   SIL Open Font License 1.1: https://openfontlicense.org */
`;
const fonts = () => NOTICE + FACES.map(([family, weight, file]) => `@font-face {
  font-family: "${family}"; font-weight: ${weight}; font-display: block;
  ascent-override: 79.4%; descent-override: 20.6%; line-gap-override: 0%;
  src: url(data:font/woff2;base64,${fs.readFileSync(path.join(ASSETS, 'fonts', file)).toString('base64')}) format("woff2");
}
`).join('');

const json = (file) => JSON.parse(fs.readFileSync(file, 'utf8'));
const crawl = (name) => ({ report: json(path.join(DATA, `${name}.crawl.json`)), meta: json(path.join(DATA, `${name}.meta.json`)) });

/**
 * The crawl of ivanchesa.com made for the mockup of the crawl report, on 23
 * December. It is from before 0.1.0: the start, the command and the settings are in its
 * own meta.json, and it ran the 38 rules that 0.1.0 has.
 */
function firstCrawl() {
  const dir = path.join(root, 'design/report/data/ivanchesa.com');
  const report = json(path.join(dir, 'crawl.json')), meta = json(path.join(dir, 'meta.json'));
  const linksIn = {};
  const seen = new Set();
  for (const e of report.crawl.edges) {
    if (e.from === e.to || seen.has(`${e.from} ${e.to}`)) continue;
    seen.add(`${e.from} ${e.to}`);
    linksIn[e.to] = (linksIn[e.to] ?? 0) + 1;
  }
  Object.assign(report.crawl, { started: meta.started, command: meta.command, settings: meta.settings });
  return { report, meta: { rules: crawl('partial-before').meta.rules, links_in: linksIn } };
}

const SETS = {
  shop: () => compare(crawl('shop-before'), crawl('shop-after')),
  same: () => compare(crawl('ivanchesa-1'), crawl('ivanchesa-2')),
  release: () => compare(firstCrawl(), crawl('ivanchesa-2')),
  partial: () => compare(crawl('partial-before'), crawl('partial-after')),
};

let html = fs.readFileSync(MOCKUP, 'utf8');
function put(open, close, text) {
  const start = html.indexOf(open), end = html.indexOf(close, start);
  if (start < 0 || end < 0) throw new Error(`mockup.html has no ${open}`);
  html = `${html.slice(0, start + open.length)}\n${text}${html.slice(end)}`;
}
put('<style id="report-fonts">', '</style>', fonts());
put('<style id="report-css">', '</style>', fs.readFileSync(path.join(ASSETS, 'report.css'), 'utf8').replace(/\r\n/g, '\n'));
for (const [key, make] of Object.entries(SETS)) {
  const model = make();
  const text = JSON.stringify(model).replace(/[<>&\u2028\u2029]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`);
  put(`<script type="application/json" id="data-${key}">`, '</script>', `${text}\n`);
  const f = model.findings;
  console.log(`${key}: ${model.compared} URLs in both, ${model.same} the same; ${f.new.length} new, ${f.solved.length} solved, ${f.left.length} left with their page, ${f.unsure.length} not comparable; ${(text.length / 1024).toFixed(1)} KB`);
}
fs.writeFileSync(MOCKUP, html);
