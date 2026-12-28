// The report of the program is not part of the application, but it says the same
// things and here there is something to open it with: its own files, put
// together as src/report/page.rs does.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { JSDOM, VirtualConsole } from 'jsdom';

const asset = (name) =>
  readFileSync(new URL(`../../src/report/assets/${name}`, import.meta.url), 'utf8');

/** What the report says about how spread a problem is, when somebody opens it. */
function sitewide({ pages, issues }) {
  const data = {
    v: 1,
    tool: 'Crawlroad',
    version: '0.1.0',
    seed: 'https://a.example/',
    started: '2026-12-27T20:35:05+01:00',
    duration: 1,
    command: 'crawlroad https://a.example/',
    settings: { include: [], exclude: [], user_agent: '' },
    truncated: false,
    interrupted: false,
    robots: null,
    sitemaps: [],
    sitemap_urls: 0,
    summary: { errors: issues.length, warnings: 0, notices: 0 },
    limits: { title: [30, 60], description: [70, 160], slow_ms: 1000, deep_clicks: 3 },
    rules: [['some-check', 'error', 'Some check', '', '', '']],
    pages,
    issues: issues.map((i) => [0, i, []]),
  };
  const pieces = {
    lang: 'en',
    text: asset('en.js'),
    shared: asset('shared.js'),
    script: asset('report.js'),
    data: JSON.stringify(data),
  };
  const html = asset('report.html').replace(/{{(\w+)}}/g, (_, name) => pieces[name] ?? '');
  const failures = [];
  const virtualConsole = new VirtualConsole();
  virtualConsole.on('jsdomError', (error) => failures.push(error));
  const { window } = new JSDOM(html, {
    runScripts: 'dangerously',
    virtualConsole,
    beforeParse(window) {
      // What it uses to draw, and jsdom does not have.
      window.ResizeObserver = class {
        observe() {}
      };
      window.document.fonts = new window.EventTarget();
    },
  });
  assert.deepEqual(failures, []);
  const check = window.document.querySelector('#rule-some-check');
  check.open = true;
  check.dispatchEvent(new window.Event('toggle'));
  assert.ok(check.querySelector('.explain'), 'the check is open');
  return check.querySelector('.sitewide')?.textContent ?? null;
}

const many = (n, folder, rest) =>
  Array.from({ length: n }, (_, i) => ({ u: `https://a.example/${folder}/${i}`, d: 1, ...rest }));
const good = { s: 200, ct: 'text/html', h: {} };
const lost = { s: 404, ct: 'text/html' };

test('broken URLs are not pages, even if there are more of them', () => {
  const pages = [...many(12, 'page', good), ...many(30, 'lost', lost)];
  assert.equal(sitewide({ pages, issues: pages.map((_, i) => i).slice(12) }), null);
});

test('a problem of nearly all the pages says on how many of them it is', () => {
  const pages = [...many(12, 'page', good), ...many(5, 'lost', lost)];
  const issues = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13];
  assert.match(sitewide({ pages, issues }), /^This is on 11 of the 12 pages\./);
});
