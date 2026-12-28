import {
  Component,
  ElementRef,
  afterRenderEffect,
  computed,
  inject,
  viewChild,
} from '@angular/core';
import { Comparisons } from '../core/comparisons';
import { OpenCrawl } from '../core/open-crawl';
import { Place } from '../core/place';
import { FinishedCrawl, SEVERITIES, SIGN_OF } from '../model/crawl';
import { Box } from '../shell/box';
import { Sign } from '../text/sign';
import { when } from '../words/dates';
import { Words } from '../words/words';

/** The crawl as a roadbook: a box for each thing to deal with, and a road that is solid where somebody has. */
@Component({
  selector: 'app-strip',
  imports: [Box, Sign],
  templateUrl: './strip.html',
  host: { class: 'holder', '(keydown)': 'walk($event)' },
})
export class Strip {
  private readonly open = inject(OpenCrawl);
  private readonly place = inject(Place).now;
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly comparisons = inject(Comparisons);
  private readonly words = inject(Words);
  protected readonly w = this.words.w;
  protected readonly t = this.words.t;

  protected readonly crawl = computed(() => this.open.finished() as FinishedCrawl);
  protected readonly lookedAt = this.open.lookedAt;
  protected readonly justEnded = this.open.justEnded;
  protected readonly canCompare = this.open.canCompare;
  protected readonly isAllSeen = computed(() =>
    this.crawl().found.every((rule) => this.lookedAt().has(rule.code)),
  );

  /** How many more pages can be indexed than in the crawl before, or how many less. */
  protected readonly since = computed(() => {
    const data = this.comparisons.before()?.data;
    const words = this.w().strip;
    if (!data) return { number: '', text: this.comparisons.previous() ? '' : words.compare };
    const more = data.counts.end - data.counts.start;
    const sign = more > 0 ? '+' : more < 0 ? '−' : '';
    return {
      number: `${sign}${this.t().num(Math.abs(more))}`,
      text: words.since(when(data.was.started, this.words.lang())),
    };
  });

  protected readonly groups = computed(() =>
    SEVERITIES.map((severity) => {
      const rules = this.crawl().found.filter((rule) => rule.severity === severity);
      return {
        severity,
        sign: SIGN_OF[severity],
        rules,
        total: rules.reduce((n, rule) => n + rule.rows.length, 0),
        pages: new Set(rules.flatMap((rule) => rule.pages)).size,
      };
    }).filter((group) => group.rules.length),
  );

  private readonly roll = viewChild<ElementRef<HTMLElement>>('roll');

  constructor() {
    // The open box is always in sight, with something of the one before.
    afterRenderEffect(() => {
      const box = this.place().box;
      const roll = this.roll()?.nativeElement;
      const open = roll?.querySelector('.is-open');
      if (!box || !roll || !open) return;
      const [a, b] = [open.getBoundingClientRect(), roll.getBoundingClientRect()];
      if (a.top < b.top + 80) roll.scrollTop += a.top - b.top - 80;
      else if (a.bottom > b.bottom - 60) roll.scrollTop += a.bottom - b.bottom + 60;
    });
  }

  /** "2 new", next to a problem that has some. */
  protected fresh(code: string): string {
    const fate = this.comparisons.before()?.fresh.find((fate) => fate.code === code);
    return fate ? this.w().strip.fresh(fate.count) : '';
  }

  /** The arrows go from box to box. The Tab key also does. */
  protected walk(event: KeyboardEvent): void {
    const boxes = [...this.host.querySelectorAll<HTMLElement>('a.box')];
    const at = boxes.indexOf(event.target as HTMLElement);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: boxes.length - 1 }[event.key];
    if (at < 0 || to === undefined) return;
    event.preventDefault();
    boxes[Math.max(0, Math.min(to, boxes.length - 1))].focus();
  }
}
