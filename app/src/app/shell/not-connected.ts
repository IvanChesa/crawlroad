import { Component, inject } from '@angular/core';
import { Api } from '../core/api';
import { Heading } from '../core/focus';
import { Sign } from '../text/sign';
import { RichText } from '../text/text';
import { Words } from '../words/words';

/** The page was opened without the program, or with an address that is no longer good. */
@Component({
  selector: 'app-not-connected',
  imports: [Heading, RichText, Sign],
  template: `
    <main class="home">
      <div class="desk-in is-out">
        <h1 appHeading class="verdict">
          <svg appSign="blocked"></svg><span>{{ w().door.title }}</span>
        </h1>
        <p class="big">{{ said() }}</p>
        <h2>{{ w().door.how }}</h2>
        <ul class="todo">
          @for (step of w().door.steps; track step) {
            <li [appRich]="step"></li>
          }
        </ul>
        <p>{{ w().door.safe }}</p>
        <p class="row">
          <button type="button" class="btn is-main" (click)="api.connect()">
            {{ w().door.tryAgain }}
          </button>
        </p>
      </div>
    </main>
  `,
  host: { class: 'stage' },
})
export class NotConnected {
  protected readonly api = inject(Api);
  private readonly words = inject(Words);
  protected readonly w = this.words.w;

  protected said(): string {
    const why = this.api.whyOut();
    return why ? this.words.of(why) : this.w().door.nobody;
  }
}
