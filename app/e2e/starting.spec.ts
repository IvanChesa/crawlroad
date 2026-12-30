import { crawlIt } from './support/actions';
import { Routes, Site } from './support/site';
import { expect, test } from './support/test';

test('an address with a mistake is told where it is written', async ({ app, watch }) => {
  watch.allow(/422/);
  const address = app.getByRole('textbox', { name: 'Address of the site' });
  const crawl = app.getByRole('button', { name: 'Crawl it' });
  for (const [written, told] of [
    ['cadence', '“cadence” is not the address of a site.'],
    ['ftp://example.com', 'The address has to start with https:// or http://, not with ftp://.'],
  ]) {
    await address.fill(written);
    await crawl.click();
    await expect(app.locator('#oops')).toContainText(told);
    await expect(address).toBeFocused();
    await expect(address).toHaveAttribute('aria-invalid', 'true');
  }
  await address.fill('example.com');
  await expect(app.locator('#oops')).toBeEmpty();

  // And one in the options, that the program refuses.
  await app.getByRole('button', { name: 'Change this' }).click();
  await app.getByRole('textbox', { name: 'Stop at this many URLs' }).fill('0');
  await crawl.click();
  await expect(app.getByRole('textbox', { name: 'Stop at this many URLs' })).toBeFocused();
  await expect(app.getByText('This value is not valid.')).toBeVisible();
});

test('the options are used, and the crawl says that it hit its limit', async ({ app, shop }) => {
  await app.getByRole('button', { name: 'Change this' }).click();
  await app.getByRole('textbox', { name: 'Stop at this many URLs' }).fill('4');
  await app.getByRole('checkbox', { name: 'CSS, scripts and fonts' }).uncheck();
  await expect(app.locator('.same pre')).toContainText('--max-pages 4 --no-resources');
  await crawlIt(app, shop);
  await expect(app.getByText('It stopped at its limit of 4 URLs.')).toBeVisible();
});

test.describe('a site that does not let the crawl start', () => {
  const closed: [string, Routes, string][] = [
    [
      'robots.txt forbids it',
      { '/robots.txt': { type: 'text/plain', body: 'User-agent: *\nDisallow: /' }, '/': {} },
      'asks robots not to crawl it',
    ],
    ['it answers 403', { '/': { status: 403 } }, 'does not let Crawlroad in'],
    ['it is not a page', { '/': { type: 'application/pdf' } }, 'There is no web page'],
  ];
  for (const [why, routes, told] of closed) {
    test(why, async ({ app }) => {
      const site = await Site.open(() => routes);
      try {
        await crawlIt(app, site);
        await expect(app.getByRole('heading', { level: 1 })).toContainText(told);
        await expect(app.getByText('This attempt is not kept with the crawls.')).toBeVisible();
      } finally {
        await site.close();
      }
    });
  }

  test('there is nobody, until somebody starts it', async ({ app, shop }) => {
    const gone = await Site.open(() => ({}));
    await gone.close();
    await crawlIt(app, gone);
    await expect(app.getByRole('heading', { level: 1 })).toHaveText(`${gone.name} does not answer`);
    await app.getByRole('button', { name: 'Change the address or the options' }).click();
    await expect(app.getByRole('textbox', { name: 'Address of the site' })).toHaveValue(
      new RegExp(gone.name),
    );
    await crawlIt(app, shop);
    await expect(app.locator('h1.verdict')).toHaveText('2 of 10 URLs have errors to fix first.');
  });
});
