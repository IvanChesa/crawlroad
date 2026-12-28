import { Component, input, model } from '@angular/core';

/** A box to tick. */
@Component({
  selector: 'app-tick',
  template: `
    <label class="tickbox"
      ><input
        type="checkbox"
        #box
        [name]="name()"
        [checked]="value()"
        (change)="value.set(box.checked)"
      /><span
        ><b>{{ label() }}</b>
        @if (hint()) {
          <small>{{ hint() }}</small>
        }
      </span></label
    >
  `,
})
export class Tick {
  readonly name = input.required<string>();
  readonly label = input.required<string>();
  readonly hint = input('');
  readonly value = model.required<boolean>();
}

/** One of several to choose: `value` is the one that is chosen. */
@Component({
  selector: 'app-choice',
  template: `
    <label class="tickbox"
      ><input
        type="radio"
        [name]="name()"
        [checked]="value() === option()"
        (change)="value.set(option())"
      /><span
        ><b>{{ label() }}</b>
        @if (hint()) {
          <small>{{ hint() }}</small>
        }
      </span></label
    >
  `,
})
export class Choice<T extends string> {
  readonly name = input.required<string>();
  readonly option = input.required<T>();
  readonly label = input.required<string>();
  readonly hint = input('');
  readonly value = model.required<T>();
}
