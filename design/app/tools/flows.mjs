// Works through the mockup as a person with only a keyboard would, and measures the large table.
//
//   node design/app/tools/flows.mjs
import { launch, sleep } from './browser.mjs';

const browser = await launch();
let failed = 0;
const said = [];
const check = (what, ok, more = '') => { if (!ok) failed++; said.push(`${ok ? 'ok  ' : 'FAIL'} ${what}${more !== '' ? ` (${more})` : ''}`); };
const active = `(() => { const e = document.activeElement; return (e.id ? '#' + e.id + ' ' : '') + e.tagName + ' ' + (e.textContent || '').trim().replace(/\\s+/g, ' ').slice(0, 60); })()`;
/** Tab until the focus is on something that matches. */
async function tabTo(page, selector, max = 60) {
  for (let k = 0; k < max; k++) { if (await page.run(`document.activeElement.matches(${JSON.stringify(selector)})`)) return true; await page.key('Tab'); }
  return false;
}
const until = async (page, code, ms) => { for (const end = Date.now() + ms; Date.now() < end; await sleep(100)) if (await page.run(code)) return true; return false; };

const flows = {
  async 'a crawl from the address to the report'(page) {
    await page.run(`document.querySelector('#address').focus()`);
    await page.type('cadence'); await page.key('Enter');
    check('an address with a mistake says so and keeps the focus', await page.run(`document.querySelector('#oops').textContent.length > 10 && document.activeElement.id === 'address' && document.activeElement.getAttribute('aria-invalid') === 'true'`));
    await page.key('a', 2); await page.type('localhost:4341'); await page.key('Enter');
    check('Enter starts the crawl', await until(page, `!!document.querySelector('#trip .odo')`, 2000));
    await sleep(3000);
    const n = await page.run(`mockupState.JOB?.n`); await sleep(1000);
    check('the counter goes up', (await page.run(`mockupState.JOB?.n`)) > n, `${n} and then more`);
    check('the open box does not lose the focus while it counts', !(await page.run(active)).startsWith('BODY'), await page.run(active));
    check('it ends on its own', await until(page, `!document.querySelector('#trip .odo') && !!document.querySelector('.verdict')`, 25000));
    check('and says so to a screen reader', await page.run(`[...document.querySelectorAll('[role=status],[aria-live]')].some((e) => e.textContent.trim())`));
    check('Tab reaches the first problem', await tabTo(page, '.desk .btn.is-main', 90)); await page.key('Enter');
    const first = await page.run(`document.querySelector('#desk h1').textContent`);
    check('it opens, with the focus on its heading', await page.run(`document.activeElement === document.querySelector('#desk h1')`), first);
    check('Tab reaches the tick', await tabTo(page, '[data-tick]', 80)); await page.key('Enter');
    check('the tick goes to the next problem', first !== await page.run(`document.querySelector('#desk h1').textContent`), await page.run(`document.querySelector('#desk h1').textContent`));
    check('and the road is solid there', await page.run(`document.querySelectorAll('.strip-roll .box.is-seen').length >= 1`));
    check('Tab reaches a URL', await tabTo(page, '.finds .url', 40)); await page.key('Enter');
    check('its sheet opens with the focus on it', await page.run(`document.querySelector('#sheet').open && document.querySelector('#sheet').contains(document.activeElement)`));
    await page.key('Escape');
    check('Escape closes it and goes back to the URL', await page.run(`!document.querySelector('#sheet').open && document.activeElement.matches('.finds .url')`), await page.run(active));
    await page.run(`history.back()`); await sleep(300);
    check('the back button of the browser goes back', await page.run(`document.querySelector('#desk h1').textContent`) === first);
  },
  async 'stopping'(page) {
    await page.run(`mockupScene('running')`); await sleep(1500);
    check('Tab reaches Stop', await tabTo(page, '[data-stop]')); await page.key('Enter');
    check('it asks, with the focus on going on', await page.run(`document.querySelector('#ask').open && document.querySelector('#ask').contains(document.activeElement)`), await page.run(active));
    await page.key('Escape');
    check('Escape goes on crawling', await page.run(`!document.querySelector('#ask').open && mockupState.JOB?.state === 'running'`));
    check('and the focus is on Stop', await page.run(`document.activeElement.matches('[data-stop]')`), await page.run(active));
    await page.key('Enter'); await page.run(`document.querySelector('#ask .btn.is-main').focus()`); await page.key('Enter');
    check('stopping gives the crawl so far', await until(page, `!!document.querySelector('.cut')`, 4000), await page.run(`document.querySelector('.cut')?.textContent.slice(0, 40)`));
    await page.run(`mockupScene('elsewhere')`); await sleep(500);
    const a = await page.run(`document.querySelector('.job .vh')?.textContent`); await sleep(1500);
    check('a crawl goes on while another is looked at', a !== await page.run(`document.querySelector('.job .vh')?.textContent`), a);
    check('and its chip leads to it', await tabTo(page, '.job')); await page.key('Enter');
    check('with the big counter', await page.run(`!!document.querySelector('#trip .odo')`));
  },
  async 'the map and the strip'(page) {
    await page.run(`mockupScene('crawl')`); await sleep(300);
    check('Tab reaches the map', await tabTo(page, '.band-strip', 90));
    await page.key('ArrowDown'); await page.key('ArrowRight'); await page.key('Enter');
    check('the arrows move in it and Enter opens a URL', await page.run(`document.querySelector('#sheet').open`), await page.run(`document.querySelector('#sheet-h').textContent`));
    await page.key('Escape');
    check('Escape goes back to the map', await page.run(`document.activeElement.matches('.band-strip')`));
    await page.run(`document.querySelector('button.box').focus()`); await page.key('End'); await page.key('Enter');
    check('End and Enter in the strip open the last box', await page.run(`mockupState.V.box === 'finish'`));
    await page.run(`mockupScene('closed')`);
    await page.run(`document.querySelector('[data-again]').click()`);
    check('with the program closed, what needs it says so', await page.run(`!document.querySelector('#toast').hidden`), await page.run(`document.querySelector('#toast').textContent`));
    await page.run(`document.querySelector('[data-reopen]').click()`);
    check('and it can connect again', await page.run(`!document.querySelector('.closed')`));
    await page.run(`mockupScene('home')`);
    await page.run(`document.querySelector('[data-delete]').click()`); await sleep(100);
    await page.run(`document.querySelector('#ask .btn.is-main').click()`); await sleep(200);
    check('deleting takes the crawl out of the list', await page.run(`document.querySelectorAll('.crawls tbody tr').length === 2`), await page.run(active));
  },
  async 'the table with 10,000 rows'(page) {
    await page.run(`mockupScene('large-urls')`); await sleep(800);
    check('it draws only what is in sight', await page.run(`document.querySelectorAll('.g-body .g-row').length < 60`), `${await page.run(`document.querySelectorAll('.g-body .g-row').length`)} rows drawn of ${await page.run(`mockupState.F.rows.length`)}`);
    const times = await page.run(`(async () => {
      const q = document.querySelector('#q'), out = {}, frame = () => new Promise((r) => requestAnimationFrame(() => setTimeout(r)));
      const time = async (f) => { const t = performance.now(); f(); document.body.offsetHeight; const js = performance.now() - t; await frame(); return js; };
      const typed = []; for (let round = 0; round < 3; round++) for (const s of ['w', 'wo', 'woo', 'wool', 'wool-', '']) typed.push(await time(() => { q.value = s; q.dispatchEvent(new Event('input', { bubbles: true })); }));
      const sorted = []; for (let round = 0; round < 2; round++) for (const k of ['url', 'status', 'issues', 'depth']) sorted.push(await time(() => document.querySelector('[data-sort="' + k + '"]')?.click()));
      const max = (a) => Math.round(Math.max(...a) * 10) / 10, mid = (a) => Math.round([...a].sort((x, y) => x - y)[a.length >> 1] * 10) / 10;
      const g = document.querySelector('#grid'), gaps = []; let last = 0;
      await new Promise((done) => { let k = 0; const step = (t) => { if (last) gaps.push(t - last); last = t; g.scrollTop = (g.scrollHeight - g.clientHeight) * (k / 180); if (k++ < 180) requestAnimationFrame(step); else done(); }; requestAnimationFrame(step); });
      await frame(); await frame();
      return { typed: max(typed), typedMid: mid(typed), sorted: max(sorted), sortedMid: mid(sorted), gap: max(gaps), gapMid: mid(gaps), late: gaps.filter((x) => x > 34).length, frames: gaps.length, end: g.querySelector('.g-body .g-row:last-child').getAttribute('aria-rowindex') };
    })()`);
    check('each key of the search takes less than 50 ms', times.typed < 50, `${times.typedMid} ms in the middle, ${times.typed} at most`);
    check('sorting takes less than 100 ms', times.sorted < 100, `${times.sortedMid} ms in the middle, ${times.sorted} at most`);
    check('it scrolls from end to end without a pause', times.late <= 2, `${times.frames} frames, ${times.gapMid} ms in the middle, ${times.gap} at most, ${times.late} late`);
    check('and gets to the last row', times.end === '10001', times.end);
    await page.run(`document.querySelector('#grid').focus()`); await page.key('Home'); await page.key('ArrowDown'); await page.key('ArrowDown'); await page.key('Enter');
    check('arrows and Enter open the third row', await page.run(`document.querySelector('#sheet').open && mockupState.S.sheet.pos === 2`));
    await page.key('Escape');
    check('Escape goes back to the table', await page.run(`document.activeElement.id === 'grid'`));
    await page.key('End');
    check('End goes to the last row', await page.run(`document.querySelector('.g-row.is-at').getAttribute('aria-rowindex') === '10001'`));
  },
  async 'movement'(page) {
    const running = `document.getAnimations().filter((a) => a.effect.getComputedTiming().duration > 0).length`;
    await page.run(`mockupScene('sheet')`); await page.run(`document.body.classList.add('has-ended')`); await sleep(100);
    check('with reduced motion nothing is animated', await page.run(running) === 0);
  },
};
async function run([name, flow]) {
  const page = await browser.page({ calm: name === 'movement', scene: name.startsWith('the table') ? 'large-urls' : 'home' });
  try { await flow(page); } catch (error) { check(name, false, error.message); }
  for (const p of page.problems) check(name, false, p);
  await page.close();
}
// The table goes first and alone: with others beside it the times would be theirs.
const [table, others] = [Object.entries(flows).filter(([name]) => name.startsWith('the table')), Object.entries(flows).filter(([name]) => !name.startsWith('the table'))];
await run(table[0]);
await Promise.all(others.map(run));
await browser.close();
console.log(said.join('\n'));
console.log(failed ? `${failed} failed.` : `All ${said.length} right.`);
process.exitCode = failed ? 1 : 0;
