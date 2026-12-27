import { Component, computed, inject } from '@angular/core';
import { Heading } from '../core/focus';
import { OpenCrawl } from '../core/open-crawl';
import { Sign } from '../text/sign';
import { RichText } from '../text/text';
import { Words } from '../words/words';
import { BackBar } from './back-bar';

/** The checks that found nothing. */
@Component({
  selector: 'app-quiet-desk',
  imports: [BackBar, Heading, RichText, Sign],
  template: `
    <app-back-bar />
    <div class="desk-in">
      <h1 appHeading>{{ t().quietChecks(rules().length) }}</h1>
      <p class="big">{{ w().problem.quietText }}</p>
      <ul class="quiet">
        @for (rule of rules(); track rule.code) {
          <li><svg appSign="ok"></svg><span [appRich]="rule.title"></span></li>
        }
      </ul>
    </div>
  `,
})
export class QuietDesk {
  private readonly crawl = inject(OpenCrawl).finished;
  protected readonly t = inject(Words).t;
  protected readonly w = inject(Words).w;
  protected readonly rules = computed(() => this.crawl()?.quiet ?? []);
}
