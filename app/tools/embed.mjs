// Puts what `ng build` made where the program embeds it: src/server/page/.
// Those files are committed, so that whoever has Rust and not Node can build
// the whole program. CI makes them again and fails if they are different.
import { readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';

const from = new URL('../dist/', import.meta.url);
const to = new URL('../../src/server/page/', import.meta.url);

const MARK = 'Made from app/ with `npm run build`. Do not edit: see app/README.md';
const FILES = {
  'index.html': ['index.html', (text) => text.replace('<head>', `<head>\n  <!-- ${MARK} -->`)],
  'main.js': ['main.js', (text) => `/* ${MARK}. Licences: /licences.txt */\n${text}`],
  'styles.css': ['styles.css', (text) => `/* ${MARK} */\n${text}`],
  '3rdpartylicenses.txt': ['licences.txt', (text) => text],
};

// A file that the program does not know would not be served. It is better to
// see it here than in the browser.
const made = readdirSync(from).filter((name) => name !== 'prerendered-routes.json');
const strange = made.filter((name) => !(name in FILES));
if (strange.length) throw new Error(`src/server/api.rs does not serve ${strange.join(', ')}`);

for (const old of readdirSync(to)) rmSync(new URL(old, to));
for (const [name, [as, change]] of Object.entries(FILES)) {
  const text = readFileSync(new URL(name, from), 'utf8').replaceAll('\r\n', '\n');
  writeFileSync(new URL(as, to), `${change(text).trimEnd()}\n`);
}
