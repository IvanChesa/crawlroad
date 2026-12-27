import { Component, computed, input } from '@angular/core';
import { Mark } from '../model/crawl';

// One shape for each state, on a grid of 16 by 16: the same as in the reports.
export const SIGNS: Record<Mark, string> = {
  ok: 'M3.5 3.5h9v9h-9z',
  file: 'M5.5 5.5h5v5h-5z',
  note: 'M4.2 4.2h7.6v7.6h-7.6z',
  redirect: 'M3.6 2.6 13.6 8 3.6 13.4Z',
  warn: 'M8 2.2 14.4 13.4H1.6Z',
  broken: 'M3.2 3.2 12.8 12.8M12.8 3.2 3.2 12.8',
  blocked: 'M2.6 8a5.4 5.4 0 1 0 10.8 0a5.4 5.4 0 1 0-10.8 0M4.9 8H11.1',
};

/** The state of a URL or of a problem. It says nothing by itself: the words go next to it. */
@Component({
  selector: 'svg[appSign]',
  template: '<svg:path [attr.d]="path()" />',
  host: {
    '[class]': '"sign s-" + appSign()',
    viewBox: '0 0 16 16',
    'aria-hidden': 'true',
    focusable: 'false',
  },
})
export class Sign {
  readonly appSign = input.required<Mark>();
  protected readonly path = computed(() => SIGNS[this.appSign()]);
}

// The few drawings of the application itself. They are ink: colour is for the state of a URL.
const ICONS = {
  tick: 'M2.5 8.5 6.2 12.2 13.5 4',
  down: 'M3.5 6 8 10.5 12.5 6',
  right: 'M6 3.5 10.5 8 6 12.5',
  left: 'M10 3.5 5.5 8 10 12.5',
};

@Component({
  selector: 'svg[appIcon]',
  template: '<svg:path [attr.d]="path()" />',
  host: { class: 'icon', viewBox: '0 0 16 16', 'aria-hidden': 'true', focusable: 'false' },
})
export class Icon {
  readonly appIcon = input.required<keyof typeof ICONS>();
  protected readonly path = computed(() => ICONS[this.appIcon()]);
}
