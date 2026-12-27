import { Component, computed, inject, input, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Fate } from '../model/comparison';
import { SIGN_OF } from '../model/crawl';
import { Sign } from '../text/sign';
import { RichText } from '../text/text';
import { Words } from '../words/words';

const FEW = 6;

/** Problems that are new, or that were solved, each one with how many times. */
@Component({
  selector: 'app-fates',
  imports: [RichText, RouterLink, Sign],
  template: `
    <ul class="fates">
      @for (fate of shown(); track fate.code) {
        <li>
          <svg [appSign]="signOf[fate.severity]"></svg>
          @if (linked().has(fate.code)) {
            <a
              class="linkbtn"
              [routerLink]="['/crawl', crawl(), 'problem', fate.code]"
              [appRich]="fate.title"
            ></a>
          } @else {
            <span [appRich]="fate.title"></span>
          }
          <b>{{ t().num(fate.count) }}</b>
        </li>
      }
    </ul>
    @if (isLong()) {
      <p>
        <button
          type="button"
          class="linkbtn"
          [attr.aria-expanded]="isOpen()"
          (click)="isOpen.set(!isOpen())"
        >
          {{ isOpen() ? w().changes.fewer : w().changes.seeProblems(fates().length) }}
        </button>
      </p>
    }
  `,
  host: { class: 'holder' },
})
export class Fates {
  readonly fates = input.required<Fate[]>();
  readonly crawl = input('');
  /** The checks that have a box in the open crawl. */
  readonly linked = input<ReadonlySet<string>>(new Set());

  protected readonly signOf = SIGN_OF;
  protected readonly t = inject(Words).t;
  protected readonly w = inject(Words).w;
  protected readonly isOpen = signal(false);
  // Nobody is asked to press a button to see one more.
  protected readonly isLong = computed(() => this.fates().length > FEW + 1);
  protected readonly shown = computed(() =>
    this.isLong() && !this.isOpen() ? this.fates().slice(0, FEW) : this.fates(),
  );
}
