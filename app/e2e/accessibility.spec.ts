import { AxeBuilder } from '@axe-core/playwright';
import { everyScreen } from './support/screens';
import { expect, test } from './support/test';

const RULES = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'];
/** On a phone the strip is a screen without its own heading, nor what is called the main part. */
const ON_THE_STRIP = ['landmark-one-main', 'page-has-heading-one'];
const KNOWN = ['label-content-name-mismatch', 'landmark-no-duplicate-banner', 'landmark-unique'];
const SIZES = { wide: { width: 1440, height: 900 }, narrow: { width: 375, height: 812 } };

for (const colorScheme of ['light', 'dark'] as const) {
  for (const [size, viewport] of Object.entries(SIZES)) {
    test.describe(`${colorScheme}, ${size}`, () => {
      // Without movement: a colour in the middle of a change is not the one that is read.
      test.use({ colorScheme, viewport, contextOptions: { reducedMotion: 'reduce' } });

      test('nothing to say about any screen', async ({ app, shop, watch }) => {
        test.setTimeout(120_000);
        await everyScreen({ app, shop, watch }, async (name) => {
          const axe = new AxeBuilder({ page: app }).withTags(RULES);
          axe.disableRules([...KNOWN, ...(name === 'the strip' ? ON_THE_STRIP : [])]);
          const { violations } = await axe.analyze();
          const found = violations.flatMap(({ id, nodes }) =>
            nodes.map((node) => `${id}: ${node.target} ${node.failureSummary}`),
          );
          expect.soft(found, name).toEqual([]);
        });
      });
    });
  }
}
