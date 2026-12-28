import { Component, computed, inject, input, output } from '@angular/core';
import { ApiError } from '../core/api';
import { KeptCrawl } from '../core/api-types';
import { Crawls } from '../core/crawls';
import { Dialogs } from '../core/dialogs';
import { Focus } from '../core/focus';
import { Notices } from '../core/notices';
import { capital, when } from '../words/dates';
import { Words } from '../words/words';
import { Ask } from './ask';

/** To the Recycle Bin and, if there is none, for ever: that is another question. */
@Component({
  selector: 'app-delete-dialog',
  imports: [Ask],
  template: `
    <app-ask (answered)="answer($event)">
      <h1 id="ask-h">{{ why() ? w().delete.foreverTitle : w().delete.title }}</h1>
      <p>
        <b>{{ crawl().site }}</b>, {{ date() }}
      </p>
      <p>
        {{ why() || w().delete.text(t().bytes(crawl().bytes)) }}
        @if (isOnly()) {
          {{ w().delete.only }}
        }
      </p>
      <p class="ask-do">
        <button type="submit" class="btn" value="" autofocus>{{ w().delete.keep }}</button>
        <button type="submit" class="btn is-main" value="yes">
          {{ why() ? w().delete.foreverYes : w().delete.yes }}
        </button>
      </p>
    </app-ask>
  `,
})
export class DeleteDialog {
  readonly crawl = input.required<KeptCrawl>();
  readonly why = input('');
  readonly closed = output();
  private readonly crawls = inject(Crawls);
  private readonly dialogs = inject(Dialogs);
  private readonly focus = inject(Focus);
  private readonly notices = inject(Notices);
  private readonly words = inject(Words);
  protected readonly t = this.words.t;
  protected readonly w = this.words.w;
  protected readonly date = computed(() => capital(when(this.crawl().started, this.words.lang())));
  protected readonly isOnly = computed(() => this.crawls.siblings(this.crawl()).length === 1);

  protected async answer(value: string): Promise<void> {
    const [crawl, isForever] = [this.crawl(), !!this.why()];
    this.closed.emit();
    if (value !== 'yes') return;
    try {
      await this.crawls.delete(crawl.id, isForever);
    } catch (error) {
      if (error instanceof ApiError && error.code === 'not_recycled' && !isForever) {
        this.dialogs.ask({ kind: 'delete', crawl, why: this.notices.reason(error) });
      } else {
        this.notices.failed(error);
      }
      return;
    }
    const { done, foreverDone } = this.w().delete;
    this.notices.toast(isForever ? foreverDone : done);
    // The button that opened this went away with its row.
    this.focus.want();
  }
}
