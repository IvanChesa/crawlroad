import { Component, inject, output } from '@angular/core';
import { Live } from '../core/live';
import { Notices } from '../core/notices';
import { Words } from '../words/words';
import { Ask } from './ask';

@Component({
  selector: 'app-stop-dialog',
  imports: [Ask],
  template: `
    <app-ask (answered)="answer($event)">
      <h1 id="ask-h">{{ w().stop.title }}</h1>
      <p>{{ w().stop.text }}</p>
      <p>{{ w().stop.more }}</p>
      <p class="ask-do">
        <button type="submit" class="btn" value="" autofocus>{{ w().stop.goOn }}</button>
        <button type="submit" class="btn is-main" value="keep">{{ w().stop.keep }}</button>
      </p>
      <p class="ask-other">
        <button type="submit" class="linkbtn" value="throw_away">{{ w().stop.throwAway }}</button>
      </p>
    </app-ask>
  `,
})
export class StopDialog {
  readonly closed = output();
  protected readonly w = inject(Words).w;
  private readonly live = inject(Live);
  private readonly notices = inject(Notices);

  protected async answer(value: string): Promise<void> {
    this.closed.emit();
    // It may have ended while somebody was thinking about it.
    if (!value || !this.live.isRunning()) return;
    try {
      await this.live.stop(value === 'keep');
    } catch (error) {
      this.notices.failed(error);
    }
  }
}
