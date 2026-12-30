import { answered, crawlIt, crawlWhole } from './support/actions';
import { expect, test } from './support/test';

/** What each browser writes in its console when nobody answers. */
const NOBODY = /ERR_|NetworkError|Could not connect|Failed to load|connection|access control/i;

test('the program killed in the middle of a crawl, and opened again', async ({
  app,
  shop,
  program,
  watch,
  context,
}) => {
  watch.allow(NOBODY);
  await crawlWhole(app, shop);
  const kept = app.url();
  shop.hold('/fruit/apples');
  await app.getByRole('button', { name: 'Crawl again' }).click();
  await expect(answered(app)).toHaveText('8');

  await program.kill();
  const alert = app.getByRole('alert');
  await expect(alert).toContainText('Crawlroad does not answer.');
  await expect(alert).toContainText('The crawl that was running was lost');
  // What is on the page can still be read.
  await expect(app.locator('.last')).toContainText('/vegetables');

  await program.open();
  await expect(alert).toContainText('This page is not connected.');
  // The page that the program opens gives its key to the other one.
  const second = await context.newPage();
  await second.goto(program.address);
  await expect(second.getByRole('button', { name: '1 crawl', exact: true })).toBeVisible();
  await expect(alert).toBeHidden();
  await app.goto(kept);
  await expect(app.locator('h1.verdict')).toHaveText('2 of 10 URLs have errors to fix first.');
});

test('quitting from the settings', async ({ app, shop, program, watch }) => {
  watch.allow(NOBODY);
  await crawlWhole(app, shop);
  await app.getByRole('button', { name: 'Settings' }).click();
  await app.getByRole('button', { name: 'Quit Crawlroad' }).click();
  await expect(app.getByRole('alert')).toContainText('Crawlroad is closed.');
  expect(await program.ended()).toBe(0);
  // What needs the program says so, and the rest goes on.
  await app.getByRole('button', { name: 'Crawl again' }).click();
  await expect(app.locator('.toast')).toHaveText('Crawlroad is closed: open it again to do this.');
  await app.getByRole('link', { name: 'Start with the first problem' }).click();
  await expect(app.getByRole('article')).toContainText('How to fix it');
});

test('quitting with a crawl running, and keeping it', async ({ app, shop, program, watch }) => {
  watch.allow(NOBODY);
  shop.hold('/fruit/apples');
  await crawlIt(app, shop);
  await expect(answered(app)).toHaveText('8');
  await app.getByRole('button', { name: 'Settings' }).click();
  await app.getByRole('button', { name: 'Quit Crawlroad' }).click();
  const ask = app.getByRole('dialog', { name: 'Quit with a crawl running?' });
  await ask.getByRole('button', { name: 'Keep it and quit' }).click();
  await expect(app.locator('.toast')).toContainText('The crawl has been kept.');
  expect(await program.ended()).toBe(0);
  await app.goto('about:blank');
  await app.goto(await program.open());
  await app.getByRole('button', { name: '1 crawl', exact: true }).click();
  await expect(app.getByText('Stopped by hand.')).toBeVisible();
});

test('an address only opens one page, and a second one is asked of the program', async ({
  app,
  program,
  browser,
  watch,
}) => {
  void watch;
  // Somebody else, with the address that was already used.
  const stranger = await browser.newContext({ locale: 'en-GB' });
  const page = await stranger.newPage();
  await page.goto(program.address);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(
    'This page is not connected to Crawlroad',
  );
  await expect(page.getByText('This address had already been used')).toBeVisible();
  await stranger.close();

  // That closed the door to both.
  watch.allow(/401/);
  await app.reload();
  await expect(app.getByText('This page is not connected to Crawlroad').first()).toBeVisible();
  await app.goto('about:blank');
  await app.goto(await program.anotherPage());
  await expect(app.getByRole('heading', { name: 'Which site?' })).toBeVisible();
  expect(new URL(app.url()).hash).toBe('');
});
