// Takes pictures of the mockup, each one two seconds after its scene is on screen.
//
//   node design/app/tools/shoot.mjs <folder> [scene:width:theme:lang ...]
//
// With no scenes, the ones of ../screenshots.
import fs from 'node:fs';
import path from 'node:path';
import { launch, sleep } from './browser.mjs';

const [dir = 'design/app/screenshots', ...wanted] = process.argv.slice(2);
const HEIGHT = { 1440: 900, 1024: 768, 375: 812 };
const USUAL = ['first:1440', 'home:1440', 'options:1440', 'running:1440', 'hour:1440', 'crawl:1440', 'problem:1440', 'urls:1440', 'sheet:1440', 'since:1440', 'finish:1440', 'other:1440', 'elsewhere:1440', 'stopped:1440', 'forbidden:1440',
  'home:1440:dark', 'problem:1440:dark', 'running:1440:dark', 'large-urls:1024', 'problem:1024', 'home:375', 'running:375', 'problem:375', 'urls:375', 'problem:1440:light:es', 'crawl:1440:light:es', 'running:375:dark:es'];
fs.mkdirSync(dir, { recursive: true });
const browser = await launch();
const list = (wanted.length ? wanted : USUAL).map((s) => s.split(':'));
const bad = [];
await Promise.all(Array.from({ length: 5 }, async () => {
  for (let shot; (shot = list.shift());) {
    const [scene, width = '1440', theme = 'light', lang = 'en', side] = shot;
    const page = await browser.page({ scene, width: +width, height: HEIGHT[width] ?? 900, theme, lang, marks: 'yes', touch: +width < 500 });
    if (side) await page.run(`mockupState.V.side = document.body.dataset.side = '${side}'`);
    await sleep(scene === 'running' ? 7000 : scene === 'hour' ? 20000 : 2200);
    await page.shoot(path.join(dir, `${[scene, width, theme === 'dark' && 'dark', lang === 'es' && 'es', side].filter(Boolean).join('-')}.png`));
    bad.push(...page.problems.map((p) => `${shot.join(':')}: ${p}`));
    await page.close();
  }
}));
await browser.close();
console.log(bad.length ? bad.join('\n') : 'No console errors and no requests to the network.');
