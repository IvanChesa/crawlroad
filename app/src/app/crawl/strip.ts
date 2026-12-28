import {
  Component,
  ElementRef,
  afterRenderEffect,
  computed,
  inject,
  viewChild,
} from '@angular/core';
import { OpenCrawl } from '../core/open-crawl';
import { Place } from '../core/place';
import { FinishedCrawl, SEVERITIES, SIGN_OF } from '../model/crawl';
import { Box } from '../shell/box';
import { Sign } from '../text/sign';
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
  protected readonly w = inject(Words).w;
  protected readonly t = inject(Words).t;

  protected readonly crawl = computed(() => this.open.finished() as FinishedCrawl);
  protected readonly lookedAt = this.open.lookedAt;
  protected readonly justEnded = this.open.justEnded;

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
