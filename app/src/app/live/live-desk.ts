import { Component, computed, inject } from '@angular/core';
import { BackBar } from '../crawl/back-bar';
import { Heading } from '../core/focus';
import { Live } from '../core/live';
import { DepthMap } from '../map/depth-map';
import { markOf } from '../model/crawl';
import { Sign } from '../text/sign';
import { UrlWords } from '../words/url-words';
import { Words } from '../words/words';

/** The map while it fills, and the last answers. */
@Component({
  selector: 'app-live-desk',
  imports: [BackBar, DepthMap, Heading, Sign],
  templateUrl: './live-desk.html',
})
export class LiveDesk {
  protected readonly live = inject(Live);
  protected readonly urlWords = inject(UrlWords);
  protected readonly t = inject(Words).t;
  protected readonly w = inject(Words).w;

  /** It is another object for each crawl. */
  protected readonly crawl = computed(() => (this.live.job(), this.live.crawl));
  protected readonly last = computed(() =>
    this.live.last().map((page) => ({ page, mark: markOf(page, 'response') })),
  );
}
