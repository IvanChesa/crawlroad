import { Component, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { KeptCrawl } from '../core/api-types';
import { Site } from '../core/crawls';
import { Dialogs } from '../core/dialogs';
import { Tally } from '../text/tally';
import { capital, when } from '../words/dates';
import { Words } from '../words/words';

/** Every crawl of a site, the last one first. */
@Component({
  selector: 'app-crawls-table',
  imports: [RouterLink, Tally],
  templateUrl: './crawls-table.html',
  host: { class: 'holder' },
})
export class CrawlsTable {
  readonly site = input.required<Site>();
  protected readonly dialogs = inject(Dialogs);
  private readonly words = inject(Words);
  protected readonly t = this.words.t;
  protected readonly w = this.words.w;

  protected name(crawl: KeptCrawl): string {
    return capital(when(crawl.started, this.words.lang()));
  }

  protected howItEnded(crawl: KeptCrawl): string {
    if (crawl.truncated) return this.w().sites.atLimit(crawl.again.options.max_urls ?? 0);
    return crawl.interrupted ? this.w().sites.byHand : '';
  }
}
