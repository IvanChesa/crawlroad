import { BrowserContext, Page, expect, test as base } from '@playwright/test';
import { Program } from './program';
import { shopBefore } from './shop';
import { Site } from './site';

/** What the pages must not do in any test, whatever it is looking at. */
export class Watch {
  private readonly wrong: string[] = [];
  private readonly allowed: RegExp[] = [];

  constructor(context: BrowserContext, own: () => string) {
    context.on('weberror', (error) => this.wrong.push(`error: ${error.error()}`));
    context.on('console', (message) => {
      if (message.type() === 'error') this.wrong.push(`console: ${message.text()}`);
    });
    // Everything stays on this computer: the pages only talk to the program.
    context.on('request', (request) => {
      const url = request.url();
      if (/^https?:/.test(url) && !url.startsWith(own())) this.wrong.push(`request: ${url}`);
    });
  }

  /** The browser itself says in the console that a request failed, and here one has to. */
  allow(what: RegExp): void {
    this.allowed.push(what);
  }

  unexpected(): string[] {
    return this.wrong.filter((text) => !this.allowed.some((allowed) => allowed.test(text)));
  }
}

interface Fixtures {
  /** The shop, before anybody has worked on it. */
  shop: Site;
  /** The program, open. */
  program: Program;
  watch: Watch;
  /** The page that the program opens. */
  app: Page;
}

export const test = base.extend<Fixtures>({
  shop: async ({}, use) => {
    const shop = await Site.open(shopBefore);
    await use(shop);
    await shop.close();
  },
  program: async ({}, use) => {
    const program = await Program.create();
    try {
      await program.open();
      await use(program);
    } finally {
      await program.remove();
    }
  },
  watch: async ({ context, program }, use) => {
    const watch = new Watch(context, () => new URL(program.address).origin);
    await use(watch);
    expect(watch.unexpected()).toEqual([]);
  },
  app: async ({ page, program, watch }, use) => {
    void watch;
    await page.goto(program.address);
    await expect(page.getByRole('heading', { name: 'Which site?' })).toBeVisible();
    await use(page);
  },
});

export { expect };
