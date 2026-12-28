import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { KeptCrawl } from '../core/api-types';
import { Crawls } from '../core/crawls';
import { Dialogs } from '../core/dialogs';
import { Live } from '../core/live';
import { Start } from '../core/start';
import { Icon } from '../text/sign';
import { Odometer } from '../text/odometer';
import { Tally } from '../text/tally';
import { capital, when } from '../words/dates';
import { Words } from '../words/words';
import { AddCrawl } from './add-crawl';
import { CrawlsTable } from './crawls-table';
import { MANY_SITES, SiteOrder, SitesView, sitesToShow } from './sites-view';

/** The sites that were crawled, each one with its last crawl. */
@Component({
  selector: 'app-site-list',
  imports: [AddCrawl, CrawlsTable, Icon, Odometer, RouterLink, Tally],
  templateUrl: './site-list.html',
  host: { class: 'sites', role: 'region', 'aria-labelledby': 'sites-h' },
})
export class SiteList {
  protected readonly crawls = inject(Crawls);
  protected readonly dialogs = inject(Dialogs);
  protected readonly live = inject(Live);
  protected readonly start = inject(Start);
  protected readonly view = inject(SitesView);
  private readonly words = inject(Words);
  protected readonly t = this.words.t;
  protected readonly w = this.words.w;

  protected readonly total = computed(() => {
    const { sites, crawls } = this.w().sites;
    const all = this.crawls.sites();
    return `${sites(all.length)}, ${crawls(this.crawls.listing()?.crawls.length ?? 0)}`;
  });

  protected readonly orders: readonly SiteOrder[] = ['last', 'errors', 'name'];
  protected readonly asOrder = (value: string): SiteOrder => value as SiteOrder;
  protected readonly isLong = computed(() => this.crawls.sites().length > MANY_SITES);
  protected readonly shown = computed(() =>
    sitesToShow(
      this.crawls.sites(),
      this.isLong() ? this.view.search() : '',
      this.isLong() ? this.view.order() : 'last',
    ),
  );

  /** "Today, 19:12. 57 URLs, cut short. Better than before." */
  protected about(crawl: KeptCrawl): string {
    const cut = crawl.truncated || crawl.interrupted ? this.w().sites.cutShort : '';
    const date = capital(when(crawl.started, this.words.lang()));
    const change = crawl.change ? ` ${this.words.of(crawl.change.says)}` : '';
    return `${date}. ${this.t().urls(crawl.summary.internal_urls)}${cut}.${change}`;
  }

  protected isAllSeen(crawl: KeptCrawl): boolean {
    return crawl.looked_at.length >= crawl.problems.length;
  }
}
