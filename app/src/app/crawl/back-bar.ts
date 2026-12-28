import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { OpenCrawl } from '../core/open-crawl';
import { Place } from '../core/place';
import { Icon } from '../text/sign';
import { Words } from '../words/words';
import { boxesOf } from './boxes';

/** On a phone the strip is one screen and the box is another: this is the way back. */
@Component({
  selector: 'app-back-bar',
  imports: [Icon, RouterLink],
  template: `
    <a class="btn" [routerLink]="strip()"
      ><svg appIcon="left"></svg><span>{{ w().strip.back }}</span></a
    ><span>{{ position() }}</span>
  `,
  host: { class: 'back' },
})
export class BackBar {
  protected readonly w = inject(Words).w;
  private readonly place = inject(Place).now;
  private readonly open = inject(OpenCrawl);

  protected readonly strip = computed(() =>
    this.place().screen === 'live' ? ['/now'] : ['/crawl', this.place().id],
  );
  protected readonly position = computed(() => {
    const crawl = this.open.finished();
    if (this.place().screen === 'live' || !crawl) return '';
    const boxes = boxesOf(crawl, this.open.canCompare());
    return this.w().strip.boxOf(boxes.indexOf(this.place().box) + 1, boxes.length);
  });
}
