import { Component, computed, inject } from '@angular/core';
import { Dialogs } from '../core/dialogs';
import { Live } from '../core/live';
import { Odometer } from '../text/odometer';
import { clock } from '../words/dates';
import { Words } from '../words/words';

/** The instrument while it counts: the biggest thing on the screen. */
@Component({
  selector: 'app-trip',
  imports: [Odometer],
  template: `
    <div class="trip">
      <p class="trip-n">
        <app-odometer [value]="progress().done" /><span class="trip-u">{{
          w().live.answered(progress().done)
        }}</span>
      </p>
      <div class="trip-t">
        <p class="trip-phase">{{ phase() }}</p>
        <div class="trip-road" aria-hidden="true"><i [style.inline-size.%]="road()"></i></div>
        <p class="trip-facts">
          <span>{{ left() }}</span><span>{{ time() }}</span>
        </p>
      </div>
      @if (canStop()) {
        <button type="button" class="btn is-stop" (click)="dialogs.ask({ kind: 'stop' })">
          {{ w().live.stop }}
        </button>
      }
    </div>
  `,
})
export class Trip {
  protected readonly dialogs = inject(Dialogs);
  protected readonly w = inject(Words).w;
  private readonly live = inject(Live);
  protected readonly progress = this.live.progress;

  protected readonly canStop = computed(
    () => !this.live.isGone() && !this.progress().stopping && this.progress().phase !== 'checks',
  );
  protected readonly phase = computed(() => {
    const { phase, stopping } = this.progress();
    const words = this.w().live.phase;
    if (stopping && phase !== 'checks') return words.stopping;
    return phase === 'pages' && this.live.crawl.named ? words.named : words[phase];
  });
  /** Not a percentage: more URLs may be known at any moment, and it goes back. */
  protected readonly road = computed(
    () => (100 * this.progress().done) / Math.max(1, this.live.known()),
  );
  protected readonly left = computed(() => {
    const { phase, queued } = this.progress();
    if (phase === 'start') return '';
    return queued ? this.w().live.atLeast(queued) : this.w().live.nothingLeft;
  });
  protected readonly time = computed(() => clock(this.progress().seconds));
}
