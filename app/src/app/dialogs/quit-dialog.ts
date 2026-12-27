import { Component, computed, inject, output } from '@angular/core';
import { Live } from '../core/live';
import { Notices } from '../core/notices';
import { Words } from '../words/words';
import { Ask } from './ask';

/** Closing the program while it crawls. */
@Component({
  selector: 'app-quit-dialog',
  imports: [Ask],
  template: `
    <app-ask (answered)="answer($event)">
      <h1 id="ask-h">{{ w().quit.title }}</h1>
      <p>{{ w().quit.text(site()) }}</p>
      <p class="ask-do">
        <button type="submit" class="btn" value="" autofocus>{{ w().quit.goOn }}</button>
        <button type="submit" class="btn is-main" value="keep">{{ w().quit.keep }}</button>
      </p>
      <p class="ask-other">
        <button type="submit" class="linkbtn" value="throw_away">{{ w().quit.lose }}</button>
      </p>
    </app-ask>
  `,
})
export class QuitDialog {
  readonly closed = output();
  private readonly live = inject(Live);
  private readonly notices = inject(Notices);
  protected readonly w = inject(Words).w;
  protected readonly site = computed(() => this.live.job()?.site ?? '');

  protected async answer(value: string): Promise<void> {
    this.closed.emit();
    if (value !== 'keep' && value !== 'throw_away') return;
    try {
      await this.live.quit(value);
      if (value === 'keep' && this.live.isRunning()) this.notices.toast(this.w().quit.closing);
    } catch (error) {
      this.notices.failed(error);
    }
  }
}
