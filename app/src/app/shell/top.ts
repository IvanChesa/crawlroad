import { Component, computed, inject } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { Api } from '../core/api';
import { KeptCrawl } from '../core/api-types';
import { Crawls } from '../core/crawls';
import { Dialogs } from '../core/dialogs';
import { Focus } from '../core/focus';
import { Live } from '../core/live';
import { Notices } from '../core/notices';
import { OpenCrawl } from '../core/open-crawl';
import { Place } from '../core/place';
import { Start } from '../core/start';
import { Icon } from '../text/sign';
import { RichText } from '../text/text';
import { crawlName } from '../words/dates';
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
  private readonly focus = inject(Focus);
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

  protected name(crawl: KeptCrawl): string {
    return crawlName(crawl, this.w(), this.words.lang());
  }

  /** The other crawl, at the same box if it has it. */
  protected pick(id: string): void {
    const { box, side } = this.place();
    const crawl = this.crawls.get(id);
    const [kind, code] = box.split('/');
    const hasIt =
      kind === 'problem'
        ? crawl?.problems.some((problem) => problem.code === code)
        : kind !== 'not-run';
    const half = side === 'strip' ? [] : hasIt ? box.split('/') : ['map'];
    // The keyboard stays in the list of crawls, to go on through it.
    this.focus.skipNext();
    void this.router.navigate(['/crawl', id, ...half]);
  }

  protected async connect(): Promise<void> {
    if (this.api.door() === 'out') await this.api.connect();
    else await this.live.reconnect();
    if (this.api.door() === 'in' && !this.live.isGone()) this.notices.say(this.w().top.connected);
  }
}
