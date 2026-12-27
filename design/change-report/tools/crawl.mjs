// Runs the crawls behind the mockup and leaves them in ../data.
//
//   cargo build --release
//   node design/change-report/tools/crawl.mjs shop               the shop, before and after its release
//   node design/change-report/tools/crawl.mjs partial <old exe>  the same, before with Crawlroad 0.1.0 and after cut short
//   node design/change-report/tools/crawl.mjs ivanchesa          https://ivanchesa.com, twice
//
// Each crawl leaves `<name>.crawl.json`, as Crawlroad writes it but for
// `edges`, and `<name>.meta.json` with what `crawl.json` does not say and the
// comparison needs: which rules ran, and how many pages link to each URL.

import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../..');
const DATA = path.resolve(here, '../data');
const EXE = path.join(root, 'target/release', process.platform === 'win32' ? 'crawlroad.exe' : 'crawlroad');
const SHOP = 'http://localhost:4321/';

/** Run a program to its end, in an empty folder of its own. */
function run(exe, args, cwd) {
  return new Promise((done, fail) => {
    const child = spawn(exe, args, { cwd, stdio: ['ignore', 'ignore', 'inherit'] });
    child.on('error', fail);
    child.on('exit', (code) => (code === 0 ? done() : fail(new Error(`${exe} ended with ${code}`))));
  });
}

async function crawl(name, url, { exe = EXE, args = [], config } = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'crawlroad-'));
  if (config) fs.writeFileSync(path.join(dir, 'crawlroad.toml'), config);
  await run(exe, [url, ...args, '--output', dir], dir);
  const report = JSON.parse(fs.readFileSync(path.join(dir, 'crawl.json'), 'utf8'));
  const html = fs.readFileSync(path.join(dir, 'report.html'), 'utf8');
  const data = JSON.parse(/id="report-data">(.*?)<\/script>/s.exec(html)[1]);
  const linksIn = {};
  for (const page of data.pages) if (page.n) linksIn[page.u] = page.n;
  delete report.crawl.edges;
  const meta = {
    note: 'What crawl.json does not say: the rules that ran, with their texts, and how many pages link to each URL.',
    rules: data.rules,
    links_in: linksIn,
  };
  fs.mkdirSync(DATA, { recursive: true });
  fs.writeFileSync(path.join(DATA, `${name}.crawl.json`), JSON.stringify(report));
  fs.writeFileSync(path.join(DATA, `${name}.meta.json`), JSON.stringify(meta));
  fs.rmSync(dir, { recursive: true });
  const s = report.summary;
  console.log(`${name}: ${s.urls} URLs, ${s.indexable_pages} indexable, ${s.errors} errors, ${s.warnings} warnings, ${s.notices} notices, ${data.rules.length} rules`);
}

/** Do something while one version of the shop is being served. */
async function serving(version, work) {
  const site = spawn(process.execPath, [path.join(here, 'test-site.mjs'), version], { stdio: ['ignore', 'pipe', 'inherit'] });
  try {
    await new Promise((ready, fail) => {
      site.stdout.once('data', ready);
      site.once('exit', () => fail(new Error('the test site did not start')));
    });
    await work();
  } finally {
    site.removeAllListeners('exit');
    site.kill();
    await new Promise((gone) => { if (site.exitCode ?? site.signalCode) gone(); else site.once('exit', gone); });
  }
}

const [what, old] = process.argv.slice(2);
if (what === 'shop') {
  await serving('before', () => crawl('shop-before', SHOP, { args: ['--check-external'] }));
  await serving('after', () => crawl('shop-after', SHOP, { args: ['--check-external'] }));
} else if (what === 'partial' && old) {
  await serving('before', () => crawl('partial-before', SHOP, { exe: path.resolve(old), args: ['--check-external'] }));
  await serving('after', () => crawl('partial-after', SHOP, { args: ['--check-external', '--max-pages', '130'], config: '[limits]\ntitle_max = 70\n' }));
} else if (what === 'ivanchesa') {
  await crawl('ivanchesa-1', 'https://ivanchesa.com');
  await crawl('ivanchesa-2', 'https://ivanchesa.com');
} else {
  console.error('Say which crawls: shop, partial <Crawlroad 0.1.0>, or ivanchesa.');
  process.exit(1);
}
