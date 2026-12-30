import { chmod, mkdir, readFile, writeFile } from 'node:fs/promises';
import { delimiter, join } from 'node:path';
import { crawlWhole } from './support/actions';
import { expect, test } from './support/test';

test('the two languages, on every screen and after reloading', async ({ app, shop }) => {
  await crawlWhole(app, shop);
  await app.getByRole('button', { name: 'Settings' }).click();
  await app.getByRole('radio', { name: 'Español' }).check({ force: true });
  await app.getByRole('button', { name: 'Hecho' }).click();
  await expect(app.locator('html')).toHaveAttribute('lang', 'es');
  await expect(app.locator('h1.verdict')).toHaveText(
    '2 de 10 URL tienen errores: empieza por ahí.',
  );
  await app.reload();
  await app.getByRole('link', { name: 'Empezar por el primer problema' }).click();
  await expect(app.getByRole('article')).toContainText('Cómo se arregla');
  await app.getByRole('link', { name: 'Sitios' }).click();
  await expect(app.getByRole('heading', { name: '¿Qué sitio?' })).toBeVisible();

  await app.getByRole('button', { name: 'Ajustes' }).click();
  await app.getByRole('radio', { name: 'English' }).check({ force: true });
  await app.getByRole('button', { name: 'Done' }).click();
  await expect(app.getByRole('heading', { name: 'Which site?' })).toBeVisible();
});

test.describe('in a browser in Spanish', () => {
  test.use({ locale: 'es-ES' });
  test('it starts in Spanish', async ({ page, program, watch }) => {
    void watch;
    await page.goto(program.address);
    await expect(page.getByRole('heading', { name: '¿Qué sitio?' })).toBeVisible();
  });
});

test('light and dark, as the computer or as somebody chooses', async ({ app }) => {
  const paper = () => app.evaluate(() => getComputedStyle(document.body).backgroundColor);
  await app.emulateMedia({ colorScheme: 'light' });
  const light = await paper();
  await app.emulateMedia({ colorScheme: 'dark' });
  const dark = await paper();
  expect(dark).not.toBe(light);

  await app.getByRole('button', { name: 'Settings' }).click();
  await app.getByRole('radio', { name: 'Light' }).check({ force: true });
  await expect.poll(paper).toBe(light);
  await app.reload();
  await expect(app.getByRole('heading', { name: 'Which site?' })).toBeVisible();
  await expect.poll(paper).toBe(light);
});

test('the folder of the crawls is told, and opened', async ({ app, program }) => {
  let opened: () => Promise<string>;
  if (process.platform === 'linux') {
    // In the place of the program that shows folders, one that writes down what it was asked for.
    const bin = join(program.home, 'bin');
    await mkdir(bin);
    await writeFile(join(bin, 'xdg-open'), `#!/bin/sh\nprintf %s "$1" > '${bin}/opened'\n`);
    await chmod(join(bin, 'xdg-open'), 0o755);
    await app.goto('about:blank');
    await program.kill();
    await app.goto(await program.open({ PATH: `${bin}${delimiter}${process.env['PATH']}` }));
    opened = () => readFile(join(bin, 'opened'), 'utf8').catch(() => '');
  } else {
    // Here it would open a window of whoever runs the tests.
    let asked = '';
    await app.route('**/api/open-folder', async (route) => {
      expect(route.request().postDataJSON()).toEqual({});
      asked = program.folder;
      await route.fulfill({ json: { opened: true } });
    });
    opened = async () => asked;
  }
  await app.getByRole('button', { name: 'Settings' }).click();
  const settings = app.getByRole('dialog', { name: 'Settings' });
  await expect(settings).toContainText(program.folder);
  await settings.getByRole('button', { name: 'Open the folder' }).click();
  await expect.poll(opened).toBe(program.folder);
});
