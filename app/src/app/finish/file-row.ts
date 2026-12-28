import { Component, inject, input, output } from '@angular/core';
import { RichText } from '../text/text';
import { Words } from '../words/words';

/** A file that can be handed over: what it is, how it is called and what can be done with it. */
@Component({
  selector: 'li[appFile]',
  imports: [RichText],
  template: `
    <div>
      <h3>{{ heading() }}</h3>
      <p [appRich]="text()"></p>
    </div>
    <p class="file-n">
      <code>{{ appFile() }}</code>
    </p>
    <p class="file-do">
      @if (!isOff()) {
        @if (canOpen()) {
          <button
            type="button"
            class="btn is-main"
            [attr.aria-label]="w().finish.openFile(appFile())"
            (click)="opened.emit()"
          >
            {{ w().finish.open }}
          </button>
        }
        <button
          type="button"
          class="btn"
          [attr.aria-label]="w().finish.saveFile(appFile())"
          (click)="saved.emit()"
        >
          {{ w().finish.save }}
        </button>
      }
    </p>
  `,
  host: { class: 'file', '[class.is-off]': 'isOff()' },
})
export class FileRow {
  /** Its name. */
  readonly appFile = input.required<string>();
  readonly heading = input.required<string>();
  readonly text = input.required<string>();
  readonly canOpen = input(false);
  /** This crawl cannot give it, and the text says why. */
  readonly isOff = input(false);
  readonly opened = output();
  readonly saved = output();
  protected readonly w = inject(Words).w;
}
