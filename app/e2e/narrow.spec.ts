import { crawlWhole } from './support/actions';
import { everyScreen } from './support/screens';
import { expect, test } from './support/test';

test.use({ viewport: { width: 375, height: 812 } });

test('nothing goes out of a narrow screen', async ({ app, shop, watch }) => {
  await everyScreen({ app, shop, watch }, async (name) => {
    const { asked, there } = await app.evaluate(() => {
      const page = document.documentElement;
      return { asked: page.scrollWidth, there: page.clientWidth };
    });
    expect.soft(asked, name).toBeLessThanOrEqual(there);
  });
});

test('on a narrow screen there is the strip or a box, one at a time', async ({ app, shop }) => {
  await crawlWhole(app, shop);
  const strip = app.getByRole('navigation', { name: 'The crawl, box by box' });
  const back = app.getByRole('link', { name: 'The strip' });
  await expect(strip).toBeHidden();
  await back.click();
  await expect(strip).toBeVisible();
  await expect(app.locator('h1.verdict')).toBeHidden();

  await strip.getByRole('link', { name: /4xx or 5xx/ }).click();
  await expect(strip).toBeHidden();
  await app.getByRole('article').getByRole('button', { name: '/missing' }).click();
  const sheet = app.getByRole('dialog');
  await expect(sheet).toContainText('404 Not Found');
  await sheet.getByRole('button', { name: 'Close' }).click();
  await app.getByRole('button', { name: 'Looked at, next one' }).click();
  await expect(app.getByRole('heading', { level: 1 })).toHaveText('Page without a <title>');
  // The back button of a phone also goes back to the strip.
  await back.click();
  await expect(strip.getByRole('link', { name: /4xx or 5xx/ })).toContainText('looked at');
});
