import { Component, computed, input } from '@angular/core';
import { Mark } from '../model/crawl';
import { SIGNS } from '../text/sign';

/**
 * What a box of the strip has over its road: the start, a problem at the side, a fork, the end. They
 * are drawn on 56 by 48, and the road is a line of the box at x = 18.
 */
@Component({
  selector: 'svg[appDrawing]',
  template: `
    @switch (appDrawing()) {
      @case ('start') {
        <svg:circle class="tipp" cx="18" cy="24" r="8" />
      }
      @case ('posts') {
        <svg:path class="post-l" d="M31 15H51M31 24H51M31 33H45" />
      }
      @case ('fork') {
        <svg:path class="way" d="M18 44C18 28 26 24 38 24" />
        <svg:path class="tipp" d="M37 16.5 48 24 37 31.5Z" />
      }
      @case ('end') {
        <svg:path class="way" d="M7 33H29" />
        <svg:path class="tipp" d="M8 14H28L18 29Z" />
      }
      @default {
        <svg:g [attr.class]="'sign s-' + appDrawing()" transform="translate(30 14) scale(1.25)">
          <svg:path [attr.d]="sign()" />
        </svg:g>
      }
    }
  `,
  host: { viewBox: '0 0 56 48', 'aria-hidden': 'true', focusable: 'false' },
})
export class Drawing {
  readonly appDrawing = input.required<'start' | 'posts' | 'fork' | 'end' | Mark>();
  protected readonly sign = computed(() => SIGNS[this.appDrawing() as Mark]);
}
