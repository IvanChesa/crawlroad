import { Component, computed, effect, inject, input, signal, untracked } from '@angular/core';
import { Router } from '@angular/router';
import { ChangedField, KeptCrawl } from '../core/api-types';
import { Comparisons } from '../core/comparisons';
import { Crawls } from '../core/crawls';
import { Files } from '../core/files';
import { Heading } from '../core/focus';
import { Live } from '../core/live';
import { Notices } from '../core/notices';
import { OpenCrawl } from '../core/open-crawl';
import { BackBar } from '../crawl/back-bar';
import { Comparison, isComing, scoreOf, totalsOf } from '../model/comparison';
import { FinishedCrawl, Mark, SEVERITIES, SIGN_OF } from '../model/crawl';
import { Sign } from '../text/sign';
import { capital, crawlName, when } from '../words/dates';
import { Words } from '../words/words';
import { Fates } from './fates';
import { Leg } from './leg';
import { LegKind } from './leg-drawing';

const VERDICT_SIGNS: Record<Comparison['data']['verdict'], Mark[]> = {
  same: ['ok'],
  calm: ['ok'],
  better: ['ok'],
  mixed: ['broken', 'ok'],
  worse: ['broken'],
};
/** Why a page left the road. The ones that are not here are not there any more. */
const OUT: Record<string, Mark> = {
  broken: 'broken',
  noindex: 'note',
  blocked: 'blocked',
  canonical: 'note',
  redirect: 'redirect',
  unreadable: 'broken',
  refresh: 'redirect',
};

/** What has changed since another crawl of the same site. */
@Component({
  selector: 'app-changes-desk',
  imports: [BackBar, Fates, Heading, Leg, Sign],
  templateUrl: './changes-desk.html',
  host: { class: 'holder' },
})
export class ChangesDesk {
  /** From the address: the crawl to compare with. Without it, the one before. */
  readonly since = input<string>();

  private readonly comparisons = inject(Comparisons);
  private readonly crawls = inject(Crawls);
  protected readonly files = inject(Files);
  private readonly live = inject(Live);
  private readonly notices = inject(Notices);
  private readonly open = inject(OpenCrawl);
  private readonly router = inject(Router);
  protected readonly words = inject(Words);
  protected readonly c = this.words.c;
  protected readonly t = this.words.t;
  protected readonly w = this.words.w;
  protected readonly severities = SEVERITIES;
  protected readonly signOf = SIGN_OF;

  protected readonly crawl = computed(() => this.open.finished() as FinishedCrawl);
  protected readonly others = computed(() => {
    const kept = this.open.kept();
    return kept ? this.crawls.siblings(kept).filter((crawl) => crawl.id !== kept.id) : [];
  });
  protected readonly from = computed(() => this.since() || this.comparisons.previous());

  private readonly read = signal<Comparison | null>(null);
  protected readonly failed = signal('');
  /** While another one is being read, the one of before is not shown as if it were it. */
  protected readonly comparison = computed(() => {
    const comparison = this.read();
    return comparison?.since === this.from() ? comparison : null;
  });
  protected readonly data = computed(() => this.comparison()?.data);

  protected readonly signs = computed(() => VERDICT_SIGNS[this.data()?.verdict ?? 'same']);
  protected readonly score = computed(() => {
    const comparison = this.comparison();
    return comparison && scoreOf(comparison);
  });
  protected readonly found = computed(() => new Set(this.crawl().found.map((rule) => rule.code)));
  protected readonly pageOf = computed(() => new Map(this.crawl().pages.map((p) => [p.u, p])));
  protected readonly dates = computed(() => {
    const data = this.data();
    const said = (iso: string) => capital(when(iso, this.words.lang()));
    return { was: said(data?.was.started ?? ''), now: said(data?.now.started ?? '') };
  });

  protected readonly steps = computed(() => {
    const data = this.data();
    if (!data) return [];
    const { num } = this.t();
    const totals = totalsOf(data);
    return data.steps.map((step, i) => {
      const comes = isComing(step.k);
      const mark = OUT[step.k];
      const kind: LegKind = comes ? 'in' : mark ? 'out' : 'gone';
      return {
        kind,
        mark: mark ?? 'broken',
        number: `${comes ? '+' : '−'}${num(step.list.length)}`,
        total: this.c().total(totals[i]),
        heading: step.t,
        text: step.why ?? '',
        urls: step.list.map((at) => data.urls[at]),
      };
    });
  });
  protected readonly changed = computed(() => {
    const data = this.data();
    const urls = data?.changed.map((at) => data.urls[at]) ?? [];
    const counts = new Map<ChangedField, number>();
    for (const url of urls) {
      for (const field of url.ch ?? []) counts.set(field, (counts.get(field) ?? 0) + 1);
    }
    const parts = [...counts].map(([field, n]) => this.c().fields[field](n));
    return { urls, text: parts.length ? this.c().changedParts(parts) : '' };
  });

  constructor() {
    effect(() => {
      const [id, since, lang] = [this.crawl().id, this.from(), this.words.lang()];
      // Without the program it is tried again when it is back.
      const isGone = this.live.isGone();
      untracked(() => {
        this.failed.set('');
        if (!since || (isGone && this.comparison())) return;
        this.comparisons.read(id, since, lang).then(
          (comparison) => {
            const isWanted = since === this.from() && lang === this.words.lang();
            if (isWanted && id === this.crawl().id) this.read.set(comparison);
          },
          (error) => since === this.from() && this.failed.set(this.notices.reason(error)),
        );
      });
    });
  }

  protected name(crawl: KeptCrawl): string {
    return crawlName(crawl, this.words.w(), this.words.lang());
  }

  protected compareWith(since: string): void {
    if (!since) return;
    void this.router.navigate([], { queryParams: { since }, queryParamsHandling: 'merge' });
  }
}
