import { Component, computed, inject, input } from '@angular/core';
import { Words } from '../words/words';

/** The counter of the instrument. The zeros in front are there, unlit, so that the figures never move. */
@Component({
  selector: 'app-odometer',
  template: `
    <span class="odo" aria-hidden="true">
      @for (digit of digits(); track $index) {
        <i [class.nil]="digit.isUnlit">{{ digit.text }}</i>
      }
    </span>
    <span class="vh">{{ t().num(value()) }}</span>
  `,
})
export class Odometer {
  readonly value = input.required<number>();
  protected readonly t = inject(Words).t;

  protected readonly digits = computed(() => {
    const figures = String(this.value());
    const all = figures.padStart(5, '0');
    return [...all].map((text, i) => ({ text, isUnlit: i < all.length - figures.length }));
  });
}
