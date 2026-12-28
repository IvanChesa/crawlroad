import { Component, computed, inject } from '@angular/core';
import { Api } from '../core/api';
import { Drawing } from '../shell/drawing';
import { RichText } from '../text/text';
import { Words } from '../words/words';
import { AddCrawl } from './add-crawl';

/** Before the first crawl: the road ahead, dashed, because nobody has driven it yet. */
@Component({
  selector: 'app-first-time',
  imports: [AddCrawl, Drawing, RichText],
  template: `
    <h2 id="ahead-h">{{ w().home.ahead }}</h2>
    <ol class="boxes ahead-road">
      @for (step of steps(); track step.draw; let first = $first; let last = $last) {
        <li class="box is-ahead" [class.is-first]="first" [class.is-last]="last">
          <span class="box-d"><svg [appDrawing]="step.draw"></svg></span>
          <span class="box-t"
            ><b>{{ step.title }}</b
            ><small>{{ step.text }}</small></span
          >
        </li>
      }
    </ol>
    <p class="stays" [appRich]="w().home.stays(about()?.folder ?? '')"></p>
    <p class="stays"><app-add-crawl /></p>
  `,
  host: { class: 'ahead', role: 'region', 'aria-labelledby': 'ahead-h' },
})
export class FirstTime {
  protected readonly w = inject(Words).w;
  protected readonly about = inject(Api).about;
  protected readonly steps = computed(() => {
    const drawings = ['start', 'broken', 'fork', 'end'] as const;
    const steps = this.w().home.aheadSteps(this.about()?.checks ?? 0);
    return steps.map((step, i) => ({ ...step, draw: drawings[i] }));
  });
}
