import { Component, computed, inject, input } from '@angular/core';
import { Summary } from '../core/api-types';
import { SEVERITIES, SIGN_OF } from '../model/crawl';
import { Words } from '../words/words';
import { Sign } from './sign';

/** Errors, warnings and notices of a crawl, in one line. */
@Component({
  selector: 'app-tally',
  imports: [Sign],
  template: `
    @for (item of items(); track item.severity) {
      <span [class.is-zero]="!item.n"
        ><svg [appSign]="item.sign"></svg><b>{{ t().num(item.n) }}</b
        ><span class="vh"> {{ t().severity[item.severity].noun(item.n) }}</span></span
      >
    }
  `,
  host: { class: 'tally' },
})
export class Tally {
  readonly of = input.required<Summary>();
  protected readonly t = inject(Words).t;

  protected readonly items = computed(() =>
    SEVERITIES.map((severity) => ({
      severity,
      sign: SIGN_OF[severity],
      n: this.of()[`${severity}s`],
    })),
  );
}
