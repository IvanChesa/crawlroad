import { Locator, Page, expect } from '@playwright/test';
import { Site } from './site';

/** Write the address of a site and start. */
export async function crawlIt(app: Page, site: Site): Promise<void> {
  await app.getByRole('textbox', { name: 'Address of the site' }).fill(site.name);
  await app.getByRole('button', { name: 'Crawl it' }).click();
}

/** How many URLs the counter of a crawl that runs says, as a screen reader hears it. */
export const answered = (app: Page): Locator => app.locator('.trip-n .vh');

/** The rows of the table, without the one of the headings. */
export const dataRows = (grid: Locator): Locator => grid.locator('.g-body').getByRole('row');

/** A crawl from the start page until it is kept and on screen. */
export async function crawlWhole(app: Page, site: Site): Promise<void> {
  await crawlIt(app, site);
  await expect(app).toHaveURL(/\/crawl\/[0-9a-f]{16}\/map$/);
  await expect(app.locator('h1.verdict')).toBeVisible();
}
