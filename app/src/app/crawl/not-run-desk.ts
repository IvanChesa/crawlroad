import { Component, computed, inject } from '@angular/core';
import { Heading } from '../core/focus';
import { OpenCrawl } from '../core/open-crawl';
import { Sign } from '../text/sign';
import { RichText } from '../text/text';
import { Words } from '../words/words';
import { BackBar } from './back-bar';

/** The checks that could not look, and why. */
@Component({
  selector: 'app-not-run-desk',
  imports: [BackBar, Heading, RichText, Sign],
  template: `
    <app-back-bar />
    <div class="desk-in">
      <h1 appHeading>{{ w().problem.notRunTitle(rules().length) }}</h1>
      <p class="big">
        {{ why() }}
      </p>
      @if (crawl()?.data?.settings?.disabled_rules?.length) {
        <p [appRich]="w().problem.notRunOff"></p>
      }
      <ul class="quiet">
        @for (rule of rules(); track rule[0]) {
          <li><svg appSign="blocked"></svg><span [appRich]="rule[2]"></span></li>
        }
      </ul>
    </div>
  `,
})
export class NotRunDesk {
  protected readonly crawl = inject(OpenCrawl).finished;
  protected readonly w = inject(Words).w;
  protected readonly why = computed(() => {
    const [crawl, words] = [this.crawl(), this.w().problem];
    if (crawl?.isWhole) return words.notRunOther;
    return crawl?.named ? words.notRunNamed : words.notRunCut;
  });
  protected readonly rules = computed(() => this.crawl()?.data.not_run ?? []);
}
