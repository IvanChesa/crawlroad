// The words of the report, for the application to say the same things with the
// same words. The report reads them as scripts, and the application needs
// modules: this copies them with an `export` at the end. The copies are not
// committed.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';

const from = new URL('../../src/report/assets/', import.meta.url);
const to = new URL('../src/app/words/report/', import.meta.url);

mkdirSync(to, { recursive: true });
for (const lang of ['en', 'es']) {
  const words = readFileSync(new URL(`${lang}.js`, from), 'utf8').replaceAll('\r\n', '\n');
  writeFileSync(new URL(`${lang}.js`, to), `${words}\nexport default TEXT;\n`);
}
