import { answered, crawlIt, crawlWhole } from './support/actions';
import { Site } from './support/site';
import { shopBefore } from './support/shop';
import { expect, test } from './support/test';

test('stopping a crawl: going on, keeping what there is and throwing it away', async ({
  app,
  shop,
}) => {
  const apples = shop.hold('/fruit/apples');
  await crawlIt(app, shop);
  await expect(answered(app)).toHaveText('8');
  const stop = app.getByRole('button', { name: 'Stop', exact: true });
  const ask = app.getByRole('dialog', { name: 'Stop the crawl?' });

  await stop.click();
  await expect(ask.getByRole('button', { name: 'Keep crawling' })).toBeFocused();
  await ask.getByRole('button', { name: 'Keep crawling' }).click();
  await expect(ask).toBeHidden();
  await expect(stop).toBeVisible();

  await stop.click();
  await ask.getByRole('button', { name: 'Stop and keep it' }).click();
  await expect(app).toHaveURL(/\/crawl\//);
  await expect(app.getByText('You stopped it at')).toBeVisible();
  await expect(app.getByRole('link', { name: /Did not run/ })).toBeVisible();

  await app.getByRole('button', { name: 'Crawl it whole' }).click();
  await expect(answered(app)).toHaveText('8');
  await stop.click();
  await ask.getByRole('button', { name: 'Stop and throw it away' }).click();
  await expect(app.locator('.toast')).toHaveText('Crawl stopped. Nothing was kept.');
  await expect(app.getByRole('button', { name: '1 crawl', exact: true })).toBeVisible();
  apples.letGo();
});

test('a second crawl waits for the first one, and starts by itself', async ({
  app,
  shop,
  watch,
}) => {
  // The program says that there is already one, and the page waits.
  watch.allow(/409/);
  const other = await Site.open(shopBefore);
  try {
    const apples = shop.hold('/fruit/apples');
    await crawlIt(app, shop);
    await expect(answered(app)).toHaveText('8');
    await app.getByRole('link', { name: 'Sites' }).click();
    await crawlIt(app, other);
    await expect(app.getByText(`Waiting for its turn: ${other.origin}`)).toBeVisible();
    // The one that runs is seen from here, and from the chip at the top.
    await expect(app.getByRole('link', { name: `Watch the crawl of ${shop.name}` })).toBeVisible();
    apples.letGo();
    await expect(app.locator('.site')).toHaveCount(2);
    await expect(app.locator('.site.is-running')).toHaveCount(0);
    await expect(app.getByRole('link', { name: other.name, exact: true })).toBeVisible();
  } finally {
    await other.close();
  }
});

test('the table of a crawl that runs, and a sheet that stays open when it ends', async ({
  app,
  shop,
}) => {
  const apples = shop.hold('/fruit/apples');
  await crawlIt(app, shop);
  await expect(answered(app)).toHaveText('8');
  await app.getByRole('link', { name: /All URLs/ }).click();
  await app.getByRole('row').filter({ hasText: '/about' }).click();
  const sheet = app.getByRole('dialog');
  await expect(sheet).toContainText('The crawl is still running');
  apples.letGo();
  await expect(app).toHaveURL(/\/crawl\/[0-9a-f]{16}\/urls/);
  await expect(app.getByRole('row').filter({ hasText: '/fruit/apples' })).toBeVisible();
});

test('a crawl that ends at once is not missed', async ({ app }) => {
  const small = await Site.open((origin) => ({
    '/': { body: `<title>One page</title><a href="${origin}/">Again</a>` },
  }));
  try {
    await crawlWhole(app, small);
    for (let i = 0; i < 5; i++) {
      const before = app.url();
      await app.getByRole('button', { name: 'Crawl again' }).click();
      await expect(app).toHaveURL((url) => /\/crawl\//.test(url.href) && url.href !== before);
      await expect(app.locator('h1.verdict')).toBeVisible();
    }
  } finally {
    await small.close();
  }
});
