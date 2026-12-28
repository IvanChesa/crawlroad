import { Component, computed, inject } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { Api } from '../core/api';
import { KeptCrawl } from '../core/api-types';
import { Crawls } from '../core/crawls';
import { Dialogs } from '../core/dialogs';
import { Live } from '../core/live';
import { Notices } from '../core/notices';
import { OpenCrawl } from '../core/open-crawl';
import { Place } from '../core/place';
import { Start } from '../core/start';
import { Icon } from '../text/sign';
import { RichText } from '../text/text';
import { capital, when } from '../words/dates';
import { Words } from '../words/words';
import { JobChip } from './job-chip';
import { Trip } from './trip';

/** The instrument: which site and which crawl this is, and what is running. */
@Component({
  selector: 'app-top',
  imports: [Icon, JobChip, RichText, RouterLink, Trip],
  templateUrl: './top.html',
  host: { class: 'holder' },
})
export class Top {
  protected readonly api = inject(Api);
  protected readonly crawls = inject(Crawls);
  protected readonly dialogs = inject(Dialogs);
  protected readonly live = inject(Live);
  protected readonly open = inject(OpenCrawl);
  protected readonly start = inject(Start);
  protected readonly words = inject(Words);
  protected readonly w = this.words.w;
  protected readonly place = inject(Place).now;
  private readonly notices = inject(Notices);
  private readonly router = inject(Router);

  protected readonly site = computed(() => {
    const { screen, id } = this.place();
    if (screen === 'home') return '';
    if (screen === 'live') return this.live.job()?.site ?? '';
    return this.crawls.get(id)?.site ?? '';
  });
  protected readonly siblings = computed(() => {
    const crawl = this.crawls.get(this.place().id);
    return crawl ? this.crawls.siblings(crawl) : [];
  });

  /** What a crawl is called in a list: when it was made, and how it ended when that matters. */
  protected name(crawl: KeptCrawl): string {
    const cut = crawl.truncated ? 'limit' : crawl.interrupted ? 'stopped' : '';
    const date = capital(when(crawl.started, this.words.lang()));
    return this.w().top.crawlName(date, crawl.summary.internal_urls, cut, crawl.note);
  }

  protected pick(id: string): void {
    void this.router.navigate(['/crawl', id]);
  }

  protected async connect(): Promise<void> {
    if (this.api.door() === 'out') await this.api.connect();
    else await this.live.reconnect();
    if (this.api.door() === 'in' && !this.live.isGone()) this.notices.say(this.w().top.connected);
  }
}
