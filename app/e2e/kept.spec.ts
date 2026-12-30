import { mkdir, readdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { crawlWhole } from './support/actions';
import { recycledBy, takeOut } from './support/recycle-bin';
import { shopAfter } from './support/shop';
import { expect, test } from './support/test';

test('the kept crawls: a note, opening an earlier one and deleting one', async ({
  app,
  shop,
  program,
}) => {
  test.skip(
    process.platform === 'darwin',
    'what a test puts in the Trash of a Mac would stay there',
  );
  await crawlWhole(app, shop);
  shop.becomes(shopAfter);
  await app.getByRole('button', { name: 'Crawl again' }).click();
  await expect(app.locator('h1.verdict')).toContainText('of 9 URLs');
  await app.getByRole('link', { name: 'Sites' }).click();

  const site = app.locator('.site').filter({ hasText: shop.name });
  await expect(site).toContainText('0 of');
  await site.getByRole('button', { name: '2 crawls' }).click();
  const crawls = app.getByRole('table', { name: `Crawls of ${shop.name}` });
  const [last, first] = [crawls.locator('tbody tr').first(), crawls.locator('tbody tr').last()];
  await expect(last).toContainText('9 URLs');
  await expect(first).toContainText('10 URLs');

  await test.step('a note', async () => {
    await first.getByRole('button', { name: /^Add a note/ }).click();
    const dialog = app.getByRole('dialog', { name: 'A note for this crawl' });
    await dialog.getByRole('textbox').fill('Before the <b>fixes</b>');
    await dialog.getByRole('button', { name: 'Save the note' }).click();
    await expect(first).toContainText('Before the <b>fixes</b>');
  });

  await test.step('opening the earlier one', async () => {
    await first.getByRole('rowheader').getByRole('link').click();
    await expect(app.locator('h1.verdict')).toHaveText('2 of 10 URLs have errors to fix first.');
    await app.goBack();
    // The site is still unfolded.
    await expect(first).toContainText('Before the');
  });

  const remove = app.getByRole('dialog', { name: 'Delete this crawl?' });
  await test.step('thinking better of it', async () => {
    await first.getByRole('button', { name: /^Delete/ }).click();
    await expect(remove.getByRole('button', { name: 'Keep it' })).toBeFocused();
    await app.keyboard.press('Escape');
    await expect(remove).toBeHidden();
    await expect(crawls.locator('tbody tr')).toHaveCount(2);
  });

  await test.step('deleting it, to the Recycle Bin', async () => {
    try {
      await first.getByRole('button', { name: /^Delete/ }).click();
      await remove.getByRole('button', { name: 'Delete the crawl' }).click();
      await expect(app.locator('.toast')).toHaveText('Crawl deleted. It is in the Recycle Bin.');
      await expect(crawls.locator('tbody tr')).toHaveCount(1);
      await expect(last).toContainText('9 URLs');
      expect(await recycledBy(program)).toHaveLength(1);
      expect(await foldersOf(program.folder)).toHaveLength(1);
    } finally {
      await takeOut(await recycledBy(program));
    }
    expect(await recycledBy(program)).toHaveLength(0);
  });
});

test('without a Recycle Bin it asks before deleting for ever', async ({
  app,
  shop,
  program,
  watch,
}) => {
  watch.allow(/409/);
  const isLinux = process.platform === 'linux';
  if (isLinux) {
    // Where the Recycle Bin would be there is something that is not a folder.
    await writeFile(join(program.home, 'data/Trash'), '');
  } else {
    const message = { en: 'It could not be moved to the Recycle Bin.', es: '' };
    await app.route(/\/api\/crawls\/[0-9a-f]+$/, (route) =>
      route.fulfill({ status: 409, json: { error: { code: 'not_recycled', message } } }),
    );
  }
  await crawlWhole(app, shop);
  await app.getByRole('link', { name: 'Sites' }).click();
  await app.getByRole('button', { name: '1 crawl' }).click();
  await app.getByRole('button', { name: /^Delete/ }).click();
  const ask = app.getByRole('dialog', { name: 'Delete this crawl?' });
  await expect(ask).toContainText('It is the only crawl of this site');
  await ask.getByRole('button', { name: 'Delete the crawl' }).click();

  const askAgain = app.getByRole('dialog', { name: 'Delete it for ever?' });
  await expect(askAgain).toContainText('could not be moved to the Recycle Bin');
  expect(await foldersOf(program.folder)).toHaveLength(1);
  await askAgain.getByRole('button', { name: 'Delete it for ever' }).click();
  await expect(app.locator('.toast')).toHaveText('Crawl deleted for ever.');
  // As before the first crawl.
  await expect(app.getByRole('heading', { name: 'What will happen' })).toBeVisible();
  expect(await foldersOf(program.folder)).toHaveLength(0);
});

test('a crawl of another copy of Crawlroad is added, once', async ({ app, shop, watch }) => {
  watch.allow(/409|422/);
  await crawlWhole(app, shop);
  await app.getByRole('link', { name: /Hand it over/ }).click();
  const saving = app.waitForEvent('download');
  await app.getByRole('button', { name: 'Save crawl.json' }).click();
  const crawl = await (await saving).path();
  await app.getByRole('link', { name: 'Sites' }).click();
  const add = app.getByLabel('Add a crawl made on the command line');

  await add.setInputFiles({
    name: 'crawl.json',
    mimeType: 'application/json',
    buffer: NOT_A_CRAWL,
  });
  await expect(app.locator('.toast')).toContainText('This is not a crawl that can be read');

  await add.setInputFiles(crawl);
  await expect(app.locator('.toast')).toContainText('This crawl is already in the folder.');
  await expect(app).toHaveURL(/\/crawl\//);
});
const NOT_A_CRAWL = Buffer.from('{"title": "a recipe"}');

test('a folder that somebody else has written in is told, and not touched', async ({
  app,
  shop,
  program,
}) => {
  await crawlWhole(app, shop);
  await mkdir(join(program.folder, 'broken.example/2026-01-01 10.00.00'), { recursive: true });
  await writeFile(join(program.folder, 'broken.example/2026-01-01 10.00.00/crawl.json'), '{"a');
  await app.getByRole('button', { name: 'Crawl again' }).click();
  await expect(app.getByRole('combobox', { name: 'Crawl' }).getByRole('option')).toHaveCount(2);
  await app.getByRole('link', { name: 'Sites' }).click();
  await app.getByText('There is a folder with a crawl that cannot be read').click();
  await expect(app.getByText('broken.example/2026-01-01 10.00.00')).toBeVisible();
});

/** The folders of the crawls of the only site there is. */
async function foldersOf(folder: string): Promise<string[]> {
  const [site] = await readdir(folder);
  return site ? readdir(join(folder, site)) : [];
}
