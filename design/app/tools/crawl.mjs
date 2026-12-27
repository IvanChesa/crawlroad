// Runs the crawls behind the mockup and leaves in ../data what each of them
// says: the data block that Crawlroad embeds in report.html and changes.html,
// in English and in Spanish, and the list of files that it wrote.
//
//   cargo build --release
//   node design/app/tools/crawl.mjs            all of them
//   node design/app/tools/crawl.mjs shop       one: shop, ivanchesa or doors
//
// Only https://ivanchesa.com is a real site. The rest is on this computer: the
// test shop of the change report, in its two versions, and closed-doors.mjs.

import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../..');
const DATA = path.resolve(here, '../data');
const WORK = path.join(root, 'target/app');
const EXE = path.join(root, 'target/release', process.platform === 'win32' ? 'crawlroad.exe' : 'crawlroad');
const SHOP = 'http://localhost:4341/';
const SHOP_SITE = path.join(root, 'design/change-report/tools/test-site.mjs');
const EXTRACT = `[extract]\nshare_title = { css = 'meta[property="og:title"]', attribute = 'content' }\n`;

const block = (file) => JSON.parse(/id="report-data">(.*?)<\/script>/s.exec(fs.readFileSync(file, 'utf8'))[1]);

function run(args, cwd) {
  return new Promise((done) => {
    const child = spawn(EXE, args, { cwd, stdio: ['ignore', 'ignore', 'pipe'] });
    let said = '';
    child.stderr.on('data', (text) => { said += text; });
    child.on('exit', (code) => done({ code, said: said.trim() }));
  });
}

/** One crawl, asked for in both languages at once: only the words are different. */
async function crawl(name, url, { args = [], config, before } = {}) {
  const dir = path.join(WORK, name);
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  if (config) fs.writeFileSync(path.join(dir, 'crawlroad.toml'), config);
  const one = async (lang) => {
    const out = path.join(dir, lang);
    const { code, said } = await run([url, ...args, '--output', out, '--lang', lang], dir);
    if (code) throw new Error(`${name}: ${said}`);
    return block(path.join(out, 'report.html'));
  };
  const [en, es] = await Promise.all(['en', 'es'].map(one));
  const files = Object.fromEntries(fs.readdirSync(path.join(dir, 'en')).map((file) => [file, fs.statSync(path.join(dir, 'en', file)).size]));
  const notRun = JSON.parse(fs.readFileSync(path.join(dir, 'en/crawl.json'), 'utf8')).rules.not_run;
  save(name, { en, es, files, not_run: notRun });
  const s = en.summary;
  console.log(`${name}: ${s.internal_urls} URLs in ${en.duration.toFixed(1)} s, ${s.errors} errors, ${s.warnings} warnings, ${s.notices} notices`);
  if (before) await compare(name, before);
}

async function compare(name, before) {
  const from = before.endsWith('.json') ? before : path.join(WORK, before, 'en');
  const sides = {};
  for (const lang of ['en', 'es']) {
    const out = path.join(WORK, name, `changes-${lang}`);
    const { code, said } = await run(['diff', from, path.join(WORK, name, 'en'), '--output', out, '--lang', lang], WORK);
    if (code) throw new Error(`${name} against ${before}: ${said}`);
    sides[lang] = block(path.join(out, 'changes.html'));
    sides.files = Object.fromEntries(fs.readdirSync(out).map((file) => [file, fs.statSync(path.join(out, file)).size]));
  }
  save(`${name}.changes`, sides);
  console.log(`${name}: ${sides.en.says}`);
}

const save = (name, data) => {
  fs.mkdirSync(DATA, { recursive: true });
  fs.writeFileSync(path.join(DATA, `${name}.json`), JSON.stringify(data));
};

/** Do something while a local site is being served. */
async function serving(script, args, work) {
  const site = spawn(process.execPath, [script, ...args], { stdio: ['ignore', 'pipe', 'inherit'] });
  try {
    await new Promise((ready, fail) => { site.stdout.once('data', ready); site.once('exit', () => fail(new Error('the site did not start'))); });
    await work();
  } finally {
    site.kill();
    await new Promise((gone) => { site.once('exit', gone); });
  }
}

const sets = {
  async shop() {
    const usual = { args: ['--check-external', '--delay', '100'], config: EXTRACT };
    await serving(SHOP_SITE, ['before', '4341', '4344'], () => crawl('shop-1', SHOP, usual));
    await serving(SHOP_SITE, ['after', '4341', '4344'], async () => {
      await crawl('shop-2', SHOP, { ...usual, args: [...usual.args, '--max-pages', '130'], before: 'shop-1' });
      await crawl('shop-3', SHOP, { ...usual, before: 'shop-1' });
    });
  },
  async ivanchesa() {
    await crawl('ivanchesa', 'https://ivanchesa.com/');
    await crawl('ivanchesa-clean', 'https://ivanchesa.com/', { config: '[rules]\ncanonicalised = false\n', before: 'ivanchesa' });
  },
  async doors() {
    await serving(path.join(here, 'closed-doors.mjs'), [], async () => {
      await crawl('door-403', 'http://localhost:4342/');
      await crawl('door-robots', 'http://localhost:4343/');
    });
    await crawl('door-refused', 'http://localhost:4344/');
    await crawl('door-dns', 'https://ivanchesa.invalid/');
  },
};

const wanted = process.argv.slice(2);
const start = (name) => (!wanted.length || wanted.includes(name) ? sets[name]() : null);
// Nothing can be listening on 4344 for the door that refuses, and the shop uses it: one after the other.
await Promise.all([start('ivanchesa'), (async () => { await start('shop'); await start('doors'); })()]);
