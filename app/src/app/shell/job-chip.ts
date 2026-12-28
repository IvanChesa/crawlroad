import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Crawls } from '../core/crawls';
import { Live } from '../core/live';
import { Place } from '../core/place';
import { Odometer } from '../text/odometer';
import { Sign } from '../text/sign';
import { Tally } from '../text/tally';
import { Words } from '../words/words';

/** The crawl that runs, or the last one that ended, seen from anywhere else. */
@Component({
  selector: 'app-job-chip',
  imports: [Odometer, RouterLink, Sign, Tally],
  template: `
    @if (live.job(); as job) {
      @if (live.isRunning()) {
        <a class="job" routerLink="/now/map" [attr.aria-label]="w().live.watch(job.site)">
          <app-odometer class="job-n" [value]="live.progress().done" />
          <span class="job-t"
            ><b>{{ job.site }}</b
            ><small>{{ w().live.chip }}{{ live.waiting() ? w().live.oneWaiting : '' }}</small></span
          >
        </a>
      } @else if (result(); as result) {
        <a class="job is-done" [routerLink]="result.link">
          <span class="job-t"
            ><b>{{ job.site }}</b
            ><small>{{ result.summary ? w().live.finished : w().live.failed }}</small></span
          >
          @if (result.summary; as summary) {
            <app-tally [of]="summary" />
          } @else {
            <svg appSign="blocked"></svg>
          }
        </a>
      }
    }
  `,
  host: { class: 'job-slot', '[hidden]': 'isHidden()' },
})
export class JobChip {
  protected readonly live = inject(Live);
  protected readonly w = inject(Words).w;
  private readonly crawls = inject(Crawls);
  private readonly place = inject(Place).now;

  protected readonly result = computed(() => {
    const outcome = this.live.outcome();
    if (outcome?.kind === 'shut' || outcome?.kind === 'failed') return { link: ['/now/map'] };
    if (outcome?.kind !== 'kept') return null;
    const crawl = this.crawls.get(outcome.crawl);
    return crawl ? { link: ['/crawl', crawl.id], summary: crawl.summary } : null;
  });

  /** Where that crawl is already on screen, it is said once. */
  protected readonly isHidden = computed(() => {
    const outcome = this.live.outcome();
    const { screen, id } = this.place();
    const isHere = screen === 'live' || (outcome?.kind === 'kept' && outcome.crawl === id);
    return isHere || !this.live.job() || (!this.live.isRunning() && !this.result());
  });
}
