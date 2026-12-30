import { Page } from '@playwright/test';
import { answered, crawlIt, crawlWhole } from './actions';
import { shopAfter } from './shop';
import { Site } from './site';
import { Watch, expect } from './test';

interface Place {
  app: Page;
  shop: Site;
  watch: Watch;
}

/** Goes through every screen and every dialog there is, and calls `look` in each one. */
export async function everyScreen(
  { app, shop, watch }: Place,
  look: (name: string) => Promise<void>,
): Promise<void> {
  const button = (name: string | RegExp) => app.getByRole('button', { name });
  const title = app.getByRole('heading', { level: 1 });
  const ask = app.locator('dialog.ask');
  /** Look at a dialog, and leave it with what changes nothing. */
  const lookAtDialog = async (name: string) => {
    await expect(ask).toBeVisible();
    await look(name);
    await app.keyboard.press('Escape');
    await expect(ask).toBeHidden();
  };

  const { origin } = new URL(app.url());
  const goTo = (path: string) => app.goto(origin + path);

  await look('the first time');
  await button('Change this').click();
  await expect(app.locator('.same pre')).toBeVisible();
  await look('the options');
  await button('Crawl it').click();
  await expect(app.locator('#oops')).not.toBeEmpty();
  await look('an address with a mistake');
  await app.reload();

  const gone = await Site.open(() => ({}));
  await gone.close();
  await crawlIt(app, gone);
  await expect(title).toContainText('does not answer');
  await look('a site that does not answer');
  await goTo('/');

  const apples = shop.hold('/fruit/apples');
  await crawlIt(app, shop);
  await expect(answered(app)).toHaveText('8');
  await look('a crawl that runs');
  await goTo('/now/urls');
  await expect(app.getByRole('grid')).toContainText('/about');
  await look('the table of a crawl that runs');
  await goTo('/');
  await button('Stop').click();
  await lookAtDialog('stopping');
  await button('Settings').click();
  await button('Quit Crawlroad').click();
  await expect(app.getByRole('dialog', { name: 'Quit with a crawl running?' })).toBeVisible();
  await lookAtDialog('quitting with a crawl running');
  apples.letGo();
  // The site is in the list since the crawl started: this is there when it has ended.
  await expect(button('1 crawl')).toBeVisible();

  shop.becomes(shopAfter);
  await crawlWhole(app, shop);
  const crawl = new URL(app.url()).pathname.replace(/\/map$/, '');
  await look('the map');
  await app.locator('.map-hl, .chips button').first().click();
  await expect(app.locator('.map-hl')).toBeVisible();
  await look('the map with some lit');

  for (const box of ['', '/urls', '/changes', '/quiet', '/not-run', '/finish']) {
    await goTo(crawl + box);
    await expect(app.locator('.desk h1')).toBeAttached();
    await look(box || 'the strip');
  }
  await goTo(`${crawl}/problem/noindex-in-sitemap`);
  await expect(app.getByRole('article')).toBeVisible();
  await look('a problem');
  await app.getByRole('article').getByRole('button', { name: '/vegetables' }).click();
  await expect(app.locator('dialog.sheet')).toBeVisible();
  await look('a sheet');

  await goTo('/');
  await button('2 crawls').click();
  await expect(app.getByRole('table')).toBeVisible();
  await look('the kept crawls');
  await button(/^Add a note/)
    .first()
    .click();
  await lookAtDialog('a note');
  await button(/^Delete/)
    .first()
    .click();
  await lookAtDialog('deleting');
  await button('Settings').click();
  await lookAtDialog('the settings');

  await button('Settings').click();
  await button('Quit Crawlroad').click();
  await expect(app.getByRole('alert')).toBeVisible();
  watch.allow(/./);
  await look('the program closed');
}
