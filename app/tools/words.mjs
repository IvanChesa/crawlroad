// The words of the reports, for the application to say the same things with the
// same words. The report reads them as scripts, and the application needs
// modules: this copies them with an `export` at the end. The copies are not
// committed.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';

const from = new URL('../../src/report/assets/', import.meta.url);
const to = new URL('../src/app/words/report/', import.meta.url);

mkdirSync(to, { recursive: true });
for (const name of ['en.js', 'es.js', 'changes.en.js', 'changes.es.js']) {
  const words = readFileSync(new URL(name, from), 'utf8').replaceAll('\r\n', '\n');
  writeFileSync(new URL(name, to), `${words}\nexport default TEXT;\n`);
}
