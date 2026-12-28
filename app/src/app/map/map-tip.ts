import { Component, ElementRef, afterRenderEffect, computed, inject, input } from '@angular/core';
import { Page, SEVERITIES, SIGN_OF, markOf } from '../model/crawl';
import { Sign } from '../text/sign';
import { SaidText } from '../text/text';
import { UrlWords } from '../words/url-words';
import { Words } from '../words/words';

/** Which URL a mark of the map is, next to it. */
@Component({
  selector: 'app-map-tip',
  imports: [SaidText, Sign],
  template: `
    <p class="tip-s">
      <svg [appSign]="mark()"></svg>&ngsp;<span>{{ urlWords.status(page()) }}</span>
    </p>
    <p>{{ page().path }}</p>
    @if (page().h?.t; as title) {
      <p class="tip-t"><bdi [appSaid]="title" [by]="page()"></bdi></p>
    }
    @if (found().length) {
      <p class="tip-i">
        @for (item of found(); track item.sign) {
          <span><svg [appSign]="item.sign"></svg> {{ item.text }}</span>
        }
      </p>
    }
  `,
  host: { class: 'tip', 'aria-hidden': 'true' },
})
export class MapTip {
  readonly page = input.required<Page>();
  /** The mark on the screen. */
  readonly spot = input.required<{ x: number; y: number; size: number }>();

  protected readonly urlWords = inject(UrlWords);
  private readonly t = inject(Words).t;
  protected readonly mark = computed(() => markOf(this.page(), 'response'));
  protected readonly found = computed(() => {
    const p = this.page();
    const n = { error: p.err, warning: p.warn, notice: p.note };
    return SEVERITIES.filter((s) => n[s]).map((s) => ({
      sign: SIGN_OF[s],
      text: this.t().severity[s].count(n[s]),
    }));
  });

  constructor() {
    const tip = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    // Above the mark, or under it if it does not fit.
    afterRenderEffect(() => {
      this.page();
      const { x, y, size } = this.spot();
      const { offsetWidth: width, offsetHeight: height } = tip;
      const left = Math.max(8, Math.min(innerWidth - width - 8, x + size / 2 - width / 2));
      tip.style.left = `${left}px`;
      tip.style.top = `${y - height - 8 < 8 ? y + size + 8 : y - height - 8}px`;
    });
  }
}
