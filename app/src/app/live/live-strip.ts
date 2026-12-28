import { Component, computed, inject } from '@angular/core';
import { Api } from '../core/api';
import { Live, liveCounts } from '../core/live';
import { Box } from '../shell/box';
import { Words } from '../words/words';

/** The strip while the crawl runs: the problems come when it ends. */
@Component({
  selector: 'app-live-strip',
  imports: [Box],
  templateUrl: './live-strip.html',
})
export class LiveStrip {
  protected readonly live = inject(Live);
  protected readonly t = inject(Words).t;
  protected readonly w = inject(Words).w;
  private readonly api = inject(Api);

  protected readonly checks = computed(() => String(this.api.about()?.checks ?? ''));
  protected readonly answers = computed(() => {
    const counts = liveCounts(this.live.progress());
    const { groups } = this.t().lenses.response;
    return (['broken', 'redirect', 'blocked'] as const).map((key) => ({
      key,
      label: groups[key].label,
      n: this.t().num(counts[key]),
    }));
  });
}
