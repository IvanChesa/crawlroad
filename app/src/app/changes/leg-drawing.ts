import { Component, computed, input } from '@angular/core';
import { Mark } from '../model/crawl';
import { SIGNS } from '../text/sign';

export type LegKind = 'start' | 'end' | 'out' | 'gone' | 'in' | 'changed' | 'same';

/** A stretch of the road of what has changed, on 130 by 84. The road itself is a line at x = 40. */
@Component({
  selector: 'svg[appLegDrawing]',
  template: `
    @switch (appLegDrawing()) {
      @case ('start') {
        <svg:circle class="tipp" cx="40" cy="26" r="12" />
      }
      @case ('end') {
        <svg:path class="tipp" d="M23 40H57L40 68Z" />
        <svg:path class="way" d="M20 74H60" />
      }
      @case ('out') {
        <svg:path class="way" d="M40 2C40 32 52 44 74 44H82" />
        <svg:path class="tipp" d="M80 31 98 44 80 57Z" />
        <svg:g [attr.class]="'sign s-' + mark()" transform="translate(102 33) scale(1.4)">
          <svg:path [attr.d]="sign()" />
        </svg:g>
      }
      @case ('gone') {
        <svg:path class="way" d="M40 2C40 32 52 44 74 44H86" />
        <svg:path class="way" d="M88 28V60" />
      }
      @case ('in') {
        <svg:path class="way" d="M4 18H12C32 18 40 32 40 58" />
      }
      @case ('changed') {
        <svg:path class="post-l" d="M40 44H70" />
        <svg:rect class="post" x="70" y="24" width="42" height="38" />
        <svg:path class="post-l" d="M77 36H105M77 44H99M77 52H105" />
      }
    }
  `,
  host: { viewBox: '0 0 130 84', 'aria-hidden': 'true', focusable: 'false' },
})
export class LegDrawing {
  readonly appLegDrawing = input.required<LegKind>();
  /** Why they went out of the road. */
  readonly mark = input<Mark>('broken');
  protected readonly sign = computed(() => SIGNS[this.mark()]);
}
