import { Component, input, model } from '@angular/core';

/** A text of the options, with its label and what is wrong with it. */
@Component({
  selector: 'app-field',
  template: `
    <label class="field"
      ><span>{{ label() }}</span
      ><input
        [type]="type()"
        [id]="'option-' + name()"
        [name]="name()"
        [class.short]="isNumber()"
        [value]="value()"
        [attr.inputmode]="isNumber() ? 'numeric' : null"
        [placeholder]="placeholder()"
        [attr.aria-invalid]="error() ? true : null"
        [attr.aria-describedby]="error() ? 'wrong-' + name() : null"
        autocomplete="off"
        autocapitalize="none"
        spellcheck="false"
        #text
        (input)="value.set(text.value)"
      />
      @if (hint()) {
        <small>{{ hint() }}</small>
      }
    </label>
    @if (error()) {
      <p class="oops" [id]="'wrong-' + name()">{{ error() }}</p>
    }
  `,
})
export class Field {
  /** As the program calls it. */
  readonly name = input.required<string>();
  readonly label = input.required<string>();
  readonly value = model.required<string>();
  readonly type = input<'text' | 'password'>('text');
  readonly isNumber = input(false);
  readonly placeholder = input('');
  readonly hint = input('');
  readonly error = input('');
}
