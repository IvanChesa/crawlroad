// Goes through every scene of the mockup in six set-ups at the same time and says what is wrong:
// console errors, requests to the network, things that do not fit, contrast below AA, controls
// without a name, repeated ids, targets that are too small, and what the Tab key does.
//
//   node design/app/tools/check.mjs
import { launch, sleep } from './browser.mjs';

const SETUPS = [
  { name: '1440 light', width: 1440, height: 900 }, { name: '1440 dark es', width: 1440, height: 900, theme: 'dark', lang: 'es' },
  { name: '1024 light es', width: 1024, height: 768, lang: 'es' }, { name: '1024 dark', width: 1024, height: 768, theme: 'dark' },
  { name: '375 light', width: 375, height: 812, touch: true }, { name: '375 dark es', width: 375, height: 812, theme: 'dark', lang: 'es', touch: true },
  { name: '320x256 (400 %)', width: 320, height: 256, calm: true },
];

/** Runs in the page. */
function audit(touch) {
  const out = [], shown = (el) => el.checkVisibility({ visibilityProperty: true, opacityProperty: false }) && !el.closest('.vh'), app = (el) => !el.closest('#review');
  const name = (el) => `${el.tagName.toLowerCase()}${el.id ? `#${el.id}` : ''}${el.className?.baseVal === undefined && el.className ? `.${String(el.className).trim().replace(/\s+/g, '.')}` : ''} "${(el.textContent || '').trim().slice(0, 30)}"`;
  const ids = new Map(); for (const el of document.querySelectorAll('[id]')) ids.set(el.id, (ids.get(el.id) ?? 0) + 1);
  for (const [id, n] of ids) if (n > 1) out.push(`id repeated: ${id}`);
  if (document.scrollingElement.scrollWidth > innerWidth) out.push(`page wider than the window: ${document.scrollingElement.scrollWidth}`);
  for (const el of document.querySelectorAll('.desk, .strip-roll, .stage, .sheet-body, .ask')) if (el.checkVisibility() && el.scrollWidth > el.clientWidth + 1) out.push(`scrolls sideways: ${name(el).slice(0, 60)} ${el.scrollWidth} > ${el.clientWidth}`);
  const lum = ([r, g, b]) => { const f = (c) => ((c /= 255) <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4); return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b); };
  const rgb = (s) => (s.match(/[\d.]+/g) ?? []).map(Number), ratio = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  const back = (el) => { for (let e = el; e; e = e.parentElement) { const c = rgb(getComputedStyle(e).backgroundColor); if (c.length === 3 || c[3] === 1) return c; } return [255, 255, 255]; };
  const seen = new Set(), walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let t; (t = walk.nextNode());) {
    const el = t.parentElement;
    if (!t.data.trim() || !shown(el) || !app(el) || el.closest(':disabled, script, style, option')) continue;
    const st = getComputedStyle(el), size = parseFloat(st.fontSize), need = size >= 24 || (size >= 18.66 && st.fontWeight >= 600) ? 3 : 4.5, r = ratio(rgb(st.color), back(el));
    if (r < need) { const key = `contrast ${r.toFixed(2)} < ${need}: ${name(el)}`; if (!seen.has(key)) { seen.add(key); out.push(key); } }
    if (size < 13) out.push(`text of ${size}px: ${name(el)}`);
  }
  for (const el of document.querySelectorAll('input[placeholder], textarea[placeholder]')) if (shown(el)) { const r = ratio(rgb(getComputedStyle(el, '::placeholder').color), back(el)); if (r < 4.5) out.push(`contrast of placeholder ${r.toFixed(2)}: ${name(el)}`); }
  for (const el of document.querySelectorAll('button, select, input, summary, .box-n, .box-t, th, td, h1, h2, h3, .leg-n, .band-dist, .tally')) if (app(el) && shown(el) && el.clientWidth && el.scrollWidth > el.clientWidth + 2 && !['hidden', 'clip', 'auto', 'scroll'].includes(getComputedStyle(el).overflowX)) out.push(`does not fit: ${name(el)} ${el.scrollWidth} > ${el.clientWidth}`);
  for (const el of document.querySelectorAll('button, select, input:not([type="radio"], [type="checkbox"]), summary, a[href]')) {
    if (!app(el) || !shown(el) || el.classList.contains('skip')) continue;
    const b = el.getBoundingClientRect(), least = touch ? 43.5 : 24, inline = getComputedStyle(el).display.startsWith('inline') && !el.matches('.btn, .chip');
    if (b.width && (b.height < least || b.width < 24) && !(inline && !touch) && !el.closest('.detail, .pairs')) out.push(`target ${Math.round(b.height)} high: ${name(el).replace(/ ".*/, '')}`);
  }
  const h1 = [...document.querySelectorAll('h1')].filter((h) => h.checkVisibility() && !h.closest('#sheet, #ask'));
  if (h1.length !== 1 && !document.querySelector('[data-side="strip"]')) out.push(`${h1.length} h1`);
  return [...new Set(out)];
}
const ROLES = new Set(['button', 'link', 'textbox', 'searchbox', 'combobox', 'checkbox', 'radio', 'grid', 'dialog', 'navigation', 'spinbutton', 'group', 'region']);
const browser = await launch(), report = new Map(), say = (what, where) => { if (!report.has(what)) report.set(what, new Set()); report.get(what).add(where); };
let looked = 0;
await Promise.all(SETUPS.map(async ({ name, ...setup }) => {
  const page = await browser.page({ ...setup, marks: 'yes' });
  const scenes = await page.run(`[...document.querySelectorAll('#rv-scene option')].map((o) => o.value)`);
  for (const scene of scenes) {
    await page.run(`mockupScene('${scene}')`);
    for (const side of setup.touch && await page.run(`document.body.dataset.screen === 'crawl'`) ? ['desk', 'strip'] : ['']) {
      if (side) await page.run(`document.body.dataset.side = mockupState.V.side = '${side}'`);
      await sleep(['running', 'hour'].includes(scene) ? 900 : 200);
      const where = `${name}: ${scene}${side === 'strip' ? ' (strip)' : ''}`;
      looked++;
      for (const what of await page.run(`(${audit})(${!!setup.touch})`)) say(what, where);
      if (!setup.lang || setup.width === 1440) for (const n of (await page.on('Accessibility.getFullAXTree')).nodes) if (!n.ignored && ROLES.has(n.role?.value) && !n.name?.value && n.role.value !== 'group') say(`no name: ${n.role.value}`, where);
      // Every stop of the Tab key has to be seen, and the focus has to go round, not stay.
      if (['1440 light', '375 dark es'].includes(name)) {
        const stops = [];
        for (let k = 0; k < 14; k++) { await page.key('Tab'); stops.push(await page.run(`(() => { const e = document.activeElement, s = getComputedStyle(e), n = e.nextElementSibling, t = e.matches('.seg input') ? getComputedStyle(n) : s, own = e.matches('.grid, .band-strip'); const b = e.getBoundingClientRect(); return { who: e.tagName + (e.id ? '#' + e.id : '') + ' ' + (e.textContent || '').trim().slice(0, 24), ok: own || e === document.body || (t.outlineStyle !== 'none' && parseFloat(t.outlineWidth) >= 2), inside: b.bottom > 0 && b.top < innerHeight }; })()`)); }
        for (const s of stops) { if (!s.ok) say(`focus not seen: ${s.who}`, where); if (!s.inside) say(`focus out of the window: ${s.who}`, where); }
        if (new Set(stops.map((s) => s.who)).size < 3) say(`the Tab key hardly moves: ${stops[0].who}`, where);
      }
    }
  }
  for (const p of page.problems) say(p, name);
  await page.close();
}));
await browser.close();
for (const [what, where] of [...report].sort()) console.log(`${what}\n    ${where.size} times, e.g. ${[...where].slice(0, 2).join(' | ')}`);
console.log(`${looked} screens looked at, ${report.size} things to look into.`);
process.exitCode = report.size ? 1 : 0;
