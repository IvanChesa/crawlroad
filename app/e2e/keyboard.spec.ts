import { Locator, Page } from '@playwright/test';
import { dataRows } from './support/actions';
import { expect, test } from './support/test';

/** With the key that somebody would use, and not by putting the focus there. */
async function tabTo(app: Page, target: Locator, key = 'Tab'): Promise<void> {
  const isThere = () => target.evaluate((element) => element === document.activeElement);
  for (let i = 0; i < 80; i++) {
    if (await isThere()) return;
    await app.keyboard.press(key);
  }
  throw new Error(`The ${key} key does not get to ${target}`);
}

test('the whole way with only the keyboard', async ({ app, shop }) => {
  const press = (key: string) => app.keyboard.press(key);
  const strip = app.getByRole('navigation', { name: 'The crawl, box by box' });
  const sheet = app.getByRole('dialog');
  const title = app.getByRole('heading', { level: 1 });

  await test.step('from the address to the first problem', async () => {
    await tabTo(app, app.getByRole('textbox', { name: 'Address of the site' }));
    await app.keyboard.type(shop.name);
    await press('Enter');
    await expect(app.locator('h1.verdict')).toBeVisible();
    await tabTo(app, app.getByRole('link', { name: 'Start with the first problem' }));
    await press('Enter');
    // A screen reader starts to read there.
    await expect(title).toHaveText('Internal URL answers with a 4xx or 5xx error');
    await expect(title).toBeFocused();
  });

  await test.step('a sheet, that gives the focus back when it is closed', async () => {
    const broken = app.getByRole('article').getByRole('button', { name: '/missing' });
    await tabTo(app, broken);
    await press('Enter');
    await expect(sheet.getByRole('heading', { level: 1 })).toBeFocused();
    await press('Escape');
    await expect(sheet).toBeHidden();
    await expect(broken).toBeFocused();
  });

  await test.step('looking at it, and the boxes with the arrows', async () => {
    await tabTo(app, app.getByRole('button', { name: 'Looked at, next one' }));
    await press('Enter');
    await expect(title).toHaveText('Page without a <title>');
    await expect(title).toBeFocused();
    const open = strip.locator('a[aria-current]');
    await tabTo(app, open, 'Shift+Tab');
    await press('Home');
    await expect(strip.getByRole('link', { name: 'The crawl depth map' })).toBeFocused();
    await press('ArrowDown');
    await press('Enter');
    await expect(title).toHaveText('All URLs');
  });

  await test.step('the table', async () => {
    const grid = app.getByRole('grid');
    await tabTo(app, grid);
    await press('End');
    await press('ArrowUp');
    const row = dataRows(grid).nth(8);
    await expect(grid).toHaveAttribute(
      'aria-activedescendant',
      (await row.getAttribute('id')) ?? '',
    );
    const path = await row.getByRole('gridcell').first().innerText();
    await press('Enter');
    await expect(sheet.getByRole('heading', { level: 1 })).toHaveText(`${shop.origin}${path}`);
    await press('Escape');
    await expect(sheet).toBeHidden();
    await expect(grid).toBeFocused();
  });

  await test.step('the map', async () => {
    await tabTo(app, strip.getByRole('link', { name: 'The crawl depth map' }), 'Shift+Tab');
    await press('Enter');
    const row = app.getByRole('listbox').first();
    await tabTo(app, row);
    await press('PageDown');
    await expect(app.getByRole('listbox').nth(1)).toBeFocused();
    await press('Enter');
    await expect(sheet.getByRole('heading', { level: 1 })).toBeFocused();
    await press('Escape');
    await expect(app.getByRole('listbox').nth(1)).toBeFocused();
  });

  await test.step('a dialog, that keeps the focus and gives it back', async () => {
    const settings = app.getByRole('button', { name: 'Settings' });
    await tabTo(app, settings, 'Shift+Tab');
    await press('Enter');
    const dialog = app.getByRole('dialog', { name: 'Settings' });
    await expect(dialog).toBeVisible();
    await tabTo(app, dialog.getByRole('radio', { name: 'English' }));
    await press('ArrowLeft');
    await expect(app.locator('html')).toHaveAttribute('lang', 'es');
    await press('ArrowRight');
    await expect(app.locator('html')).toHaveAttribute('lang', 'en');
    await press('Escape');
    await expect(dialog).toBeHidden();
    await expect(settings).toBeFocused();
  });

  await test.step('straight to the open box', async () => {
    await app.reload();
    await expect(app.locator('h1.verdict')).toBeVisible();
    await tabTo(app, app.getByRole('link', { name: 'Skip to the open box' }));
    await press('Enter');
    await press('Tab');
    await expect(app.locator('#desk :focus')).toBeAttached();
  });
});
