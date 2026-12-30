import { readFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { Page } from '@playwright/test';
import { answered, crawlIt, dataRows } from './support/actions';
import { shopAfter } from './support/shop';
import { expect, test } from './support/test';

test('from the first crawl to handing over what has changed', async ({
  app,
  shop,
  watch,
  context,
}) => {
  // Firefox looks for the icon of the reports, and they do not let it.
  watch.allow(/favicon\.ico/);
  const strip = app.getByRole('navigation', { name: 'The crawl, box by box' });
  const sheet = app.getByRole('dialog');
  const heading = (name: string | RegExp) => app.getByRole('heading', { level: 1, name });

  await test.step('the first crawl, watched while it goes', async () => {
    await expect(app.getByRole('heading', { name: 'What will happen' })).toBeVisible();
    const apples = shop.hold('/fruit/apples');
    await crawlIt(app, shop);
    await apples.asked;
    // Everything but the apples: the crawl knows that they are missing.
    await expect(answered(app)).toHaveText('8');
    await expect(app.locator('.trip')).toContainText('at least 1 to go');
    await expect(heading(`Crawling ${shop.name}`)).toBeAttached();
    await expect(app.locator('.last li').filter({ hasText: '/missing' })).toContainText('404');
    apples.letGo();
    await expect(heading('2 of 10 URLs have errors to fix first.')).toBeVisible();
    await expect(app).toHaveURL(/\/crawl\/[0-9a-f]{16}\/map$/);
  });

  await test.step('a problem and its sheet', async () => {
    await app.getByRole('link', { name: 'Start with the first problem' }).click();
    await expect(heading('Internal URL answers with a 4xx or 5xx error')).toBeVisible();
    await expect(app.getByRole('article')).toContainText('How to fix it');
    await app.getByRole('button', { name: '/missing' }).click();
    await expect(sheet.getByRole('heading', { level: 1 })).toHaveText(`${shop.origin}/missing`);
    await expect(sheet).toContainText('404 Not Found');
    // Who links to it, and from there to that page.
    await sheet.getByRole('button', { name: '/', exact: true }).last().click();
    await expect(sheet.getByRole('heading', { level: 1 })).toHaveText(`${shop.origin}/`);
    await sheet.getByRole('button', { name: 'Back to /missing' }).click();
    await expect(sheet).toContainText('404 Not Found');
    await sheet.getByRole('button', { name: 'Close' }).click();
    await expect(sheet).toBeHidden();
  });

  await test.step('marking it as looked at, which is remembered', async () => {
    await app.getByRole('button', { name: 'Looked at, next one' }).click();
    await expect(heading('Page without a <title>')).toBeVisible();
    const broken = strip.getByRole('link', { name: /4xx or 5xx/ });
    await expect(broken).toContainText('looked at');
    await app.reload();
    await expect(heading('Page without a <title>')).toBeVisible();
    await expect(broken).toContainText('looked at');
    await expect(strip.getByText('looked at', { exact: true })).toHaveCount(1);
  });

  await test.step('crawling again after the fixes', async () => {
    shop.becomes(shopAfter);
    await app.getByRole('button', { name: 'Crawl again' }).click();
    await expect(heading('1 of 9 URLs has an error to fix first.')).toBeVisible();
    await expect(app.getByRole('combobox', { name: 'Crawl' }).getByRole('option')).toHaveCount(2);
  });

  await test.step('what has changed', async () => {
    await strip.getByRole('link', { name: /What has changed/ }).click();
    await expect(heading('Worse in some things, better in others.')).toBeVisible();
    const part = (name: string) =>
      app.locator('section').filter({ has: app.getByRole('heading', { name }) });
    await expect(part('What is new')).toContainText('Sitemap lists a noindex page');
    await expect(part('What was solved')).toContainText('4xx or 5xx error');
    await expect(part('What was solved')).toContainText('Page without a <title>');
    const lost = app.locator('.leg').filter({ hasText: '/vegetables' });
    await expect(lost).toContainText('−1');
    await expect(lost).toContainText('with a noindex');
  });

  await test.step('the table of every URL', async () => {
    await strip.getByRole('link', { name: /All URLs/ }).click();
    const grid = app.getByRole('grid');
    await expect(app.getByText('9 URLs, sorted by')).toBeVisible();
    await app.getByRole('searchbox', { name: 'Search' }).fill('fruit/');
    await expect(app.getByText(/^2 of 9 URLs/)).toBeVisible();
    await expect(dataRows(grid)).toHaveCount(2);
    await grid.getByRole('button', { name: 'URL' }).click();
    await expect(dataRows(grid).first()).toContainText('/fruit/apples');
    await dataRows(grid).filter({ hasText: '/fruit/pears' }).click();
    await expect(sheet).toContainText('Pears from the valley, by the kilo');
    await expect(sheet).toContainText('What changed');
    await sheet.getByRole('button', { name: 'Close' }).click();

    const list = await saved(app, () =>
      app.getByRole('button', { name: 'Save this list as CSV' }).click(),
    );
    expect(list.name).toMatch(/[ _]list\.csv$/);
    expect(list.text.trim().split('\n')).toHaveLength(3);
    await app.getByRole('button', { name: 'Clear the filters' }).click();
    await expect(dataRows(grid)).toHaveCount(9);
  });

  await test.step('handing it over: every file is saved, and is what it says', async () => {
    await strip.getByRole('link', { name: /Hand it over/ }).click();
    await expect(heading('Hand it over')).toBeVisible();
    const save = (name: string) =>
      saved(app, () => app.getByRole('button', { name: `Save ${name}`, exact: true }).click());

    // The reports open without the program and without a connection.
    for (const [name, says] of [
      ['report.html', '1 of 9 URLs has an error to fix first.'],
      ['changes.html', 'Worse in some things, better in others.'],
    ]) {
      const file = await save(name);
      expect(file.name).toMatch(new RegExp(`${name}$`));
      const report = await context.newPage();
      await report.goto(file.url);
      await expect(report.getByRole('heading', { level: 1 })).toContainText(shop.name);
      await expect(report.locator('body')).toContainText(says);
      await report.close();
    }

    const pages = await save('pages.csv');
    expect(pages.text).toContain(`${shop.origin}/fruit/pears`);
    const issues = await save('issues.csv');
    expect(issues.text).toContain('noindex-in-sitemap');
    const links = await save('links.csv');
    expect(links.text).toContain(`${shop.origin}/old-offer`);
    const changes = await save('changes.csv');
    expect(changes.text).toContain(`${shop.origin}/vegetables`);
    const sitemap = await save('sitemap.xml');
    expect(sitemap.text).toContain(`<loc>${shop.origin}/fruit/pears</loc>`);
    expect(sitemap.text).not.toContain('/vegetables');
    const crawl = await save('crawl.json');
    expect(JSON.parse(crawl.text)).toMatchObject({ crawl: { seed: `${shop.origin}/` } });
  });

  await test.step('a report in another tab, and in the other language', async () => {
    await app.getByRole('radio', { name: 'Español' }).check({ force: true });
    const opening = context.waitForEvent('page');
    await app.getByRole('button', { name: 'Open report.html' }).click();
    const report = await opening;
    await expect(report.locator('body')).toContainText(`Informe del rastreo de ${shop.name}`);
    await report.close();
    // The application stays in its own.
    await expect(heading('Hand it over')).toBeVisible();
  });
});

/** What the browser saves after `action`. */
async function saved(page: Page, action: () => Promise<void>) {
  const saving = page.waitForEvent('download');
  await action();
  const download = await saving;
  const name = download.suggestedFilename();
  const path = test.info().outputPath(name);
  await download.saveAs(path);
  return { name, url: pathToFileURL(path).href, text: await readFile(path, 'utf8') };
}
