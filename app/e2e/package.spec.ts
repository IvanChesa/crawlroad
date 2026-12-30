import { mkdtemp, readFile, realpath, rm, writeFile } from 'node:fs/promises';
import { homedir, tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { expect, test } from '@playwright/test';
import { answered, crawlIt } from './support/actions';
import { closeItsWindow, doubleClick, foldersOpen, whoTalksTo } from './support/desktop';
import { addressFrom, EXE, start } from './support/program';
import { shopBefore } from './support/shop';
import { Site } from './support/site';

// `CRAWLROAD_PACKAGE` is the folder that comes out of what people download. In the CI it is opened as
// they do, without saying anything: with the folder, the port and the browser that it chooses. On the
// computer of somebody that would be their folder and their browser, and it is told others.
const isCi = !!process.env['CI'];
const PACKAGE = resolve(process.env['CRAWLROAD_PACKAGE'] ?? '');
const { platform } = process;
const OPENER = { win32: 'Open Crawlroad.cmd', darwin: 'Open Crawlroad.command' };
const opener = join(PACKAGE, OPENER[platform as 'win32'] ?? 'Open Crawlroad.sh');

test('what is downloaded opens with a double click, and crawls a site', async ({ page }) => {
  test.skip(!isCi && platform === 'darwin', 'on a Mac it cannot be told another folder');
  const home = await mkdtemp(join(await realpath(tmpdir()), 'crawlroad-e2e-'));
  const port = isCi ? 7623 : 21_900;
  const folder = join(isCi ? homedir() : home, 'Crawlroad');
  const own = ['--no-browser', '--port', `${port}`, '--folder', folder, '--state', `${home}/state`];
  const args = isCi ? [] : own;
  const isOpen = () =>
    fetch(`http://127.0.0.1:${port}/`).then(
      ({ ok }) => ok,
      () => false,
    );
  /** Of another page of the program that is already open. */
  const address = () =>
    addressFrom(start(join(PACKAGE, `crawlroad${EXE}`), isCi ? ['--no-browser'] : own));
  const shop = await Site.open(shopBefore);

  if (platform === 'linux') {
    await writeFile(join(home, 'browser'), `#!/bin/sh\necho "$1" > '${home}/opened'\n`, {
      mode: 0o755,
    });
    process.env['BROWSER'] = join(home, 'browser');
  }
  expect(await isOpen(), 'nothing is open at that port yet').toBe(false);

  await test.step('opening it', async () => {
    await doubleClick(opener, args);
    await expect.poll(isOpen, { timeout: 30_000 }).toBe(true);
  });

  if (isCi) {
    await test.step('it opens the browser', async () => {
      if (platform === 'linux') {
        const opened = () => readFile(join(home, 'opened'), 'utf8').catch(() => '');
        await expect.poll(opened).toMatch(/^http:\/\/127\.0\.0\.1:7623\/#\S{20,}\n$/);
      } else {
        const others = async () =>
          (await whoTalksTo(port)).filter((name) => !name.startsWith('crawlroad'));
        await expect.poll(others, { timeout: 60_000 }).not.toEqual([]);
        console.log('The browser that it opened:', await others());
      }
    });
  }

  await test.step('crawling a site', async () => {
    await page.goto(await address());
    await crawlIt(page, shop);
    await expect(page.locator('h1.verdict')).toHaveText('2 of 10 URLs have errors to fix first.');
  });

  if (isCi) {
    await test.step('opening the folder of the crawls', async () => {
      await page.getByRole('button', { name: 'Settings' }).click();
      await page.getByRole('button', { name: 'Open the folder' }).click();
      const shown = platform === 'linux' ? 'Crawlroad' : folder;
      await expect.poll(foldersOpen, { timeout: 30_000 }).toContain(shown);
      await page.keyboard.press('Escape');
    });
  }

  // On Linux there is no window here: tests/server.rs has it.
  if (isCi && platform !== 'linux') {
    await test.step('closing its window with a crawl running, that is kept', async () => {
      shop.hold('/fruit/apples');
      await page.getByRole('button', { name: 'Crawl again' }).click();
      await expect(answered(page)).toHaveText('8');
      await closeItsWindow();
      await expect.poll(isOpen, { timeout: 30_000 }).toBe(false);
      await doubleClick(opener, args);
      await expect.poll(isOpen, { timeout: 30_000 }).toBe(true);
      await page.goto('about:blank');
      await page.goto(await address());
      await page.getByRole('button', { name: '2 crawls' }).click();
      await expect(page.getByText('Stopped by hand.')).toBeVisible();
    });
  }

  await test.step('quitting', async () => {
    await page.getByRole('button', { name: 'Settings' }).click();
    await page.getByRole('button', { name: 'Quit Crawlroad' }).click();
    await expect.poll(isOpen).toBe(false);
  });
  await shop.close();
  await rm(home, { recursive: true, force: true, maxRetries: 10 });
});
