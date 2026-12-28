import { Component, computed, effect, inject } from '@angular/core';
import { Title } from '@angular/platform-browser';
import { Crawls } from '../core/crawls';
import { Live } from '../core/live';
import { Words } from '../words/words';
import { FirstTime } from './first-time';
import { NewCrawl } from './new-crawl';
import { SiteList } from './site-list';

/** A new crawl, and the sites that were crawled before. */
@Component({
  selector: 'app-home',
  imports: [FirstTime, NewCrawl, SiteList],
  template: `
    <main class="home" id="desk" tabindex="-1">
      @if (live.hasLostCrawl() && !live.isGone()) {
        <p class="aside">{{ w().live.lost }}</p>
      }
      <app-new-crawl />
      @if (listing(); as listing) {
        @if (isFirst()) {
          <app-first-time />
        } @else {
          <app-site-list />
        }
      }
    </main>
  `,
  host: { class: 'holder' },
})
export class Home {
  protected readonly live = inject(Live);
  protected readonly listing = inject(Crawls).listing;
  protected readonly w = inject(Words).w;
  protected readonly isFirst = computed(
    () => !this.listing()?.crawls.length && !this.live.isRunning() && !this.live.waiting(),
  );

  constructor() {
    const title = inject(Title);
    effect(() => title.setTitle(`${this.w().home.title} Crawlroad`));
  }
}
