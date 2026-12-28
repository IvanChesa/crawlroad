import { Component, computed, inject, input, output } from '@angular/core';
import { Api } from '../core/api';
import { KeptCrawl } from '../core/api-types';
import { Crawls } from '../core/crawls';
import { Notices } from '../core/notices';
import { capital, when } from '../words/dates';
import { Words } from '../words/words';
import { Ask } from './ask';

@Component({
  selector: 'app-note-dialog',
  imports: [Ask],
  template: `
    <app-ask (answered)="answer($event, note.value)">
      <h1 id="ask-h">{{ w().note.title }}</h1>
      <p>{{ crawl().site }}, {{ date() }}</p>
      <label class="field"
        ><span>{{ w().note.label }}</span
        ><input
          #note
          [value]="crawl().note"
          [attr.maxlength]="longest()"
          [placeholder]="w().note.example"
          autocomplete="off"
          autofocus
      /></label>
      <p class="ask-do">
        <!-- Not a submit: the Enter key in the text is for the other one. -->
        <button #leave type="button" class="btn" (click)="leave.closest('dialog')?.close()">
          {{ w().note.leave }}
        </button>
        <button type="submit" class="btn is-main" value="yes">{{ w().note.save }}</button>
      </p>
    </app-ask>
  `,
})
export class NoteDialog {
  readonly crawl = input.required<KeptCrawl>();
  readonly closed = output();
  private readonly api = inject(Api);
  private readonly crawls = inject(Crawls);
  private readonly notices = inject(Notices);
  private readonly words = inject(Words);
  protected readonly w = this.words.w;
  protected readonly longest = computed(() => this.api.about()?.limits.note ?? 200);
  protected readonly date = computed(() => capital(when(this.crawl().started, this.words.lang())));

  protected async answer(value: string, note: string): Promise<void> {
    this.closed.emit();
    if (value !== 'yes') return;
    try {
      await this.crawls.note(this.crawl().id, note.trim());
    } catch (error) {
      this.notices.failed(error);
    }
  }
}
