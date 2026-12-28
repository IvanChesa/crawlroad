import { Component, computed, inject, input, linkedSignal } from '@angular/core';
import { ChangedUrl } from '../core/api-types';
import { Mark, shortUrl } from '../model/crawl';
import { PageButton } from '../text/page-button';
import { UrlText } from '../text/text';
import { Words } from '../words/words';
import { LegDrawing, LegKind } from './leg-drawing';
import { Pairs } from './pairs';

/** How many URLs are there without asking for more, and how many come each time. */
const FIRST = 2;
const MORE = 200;

/** A stretch of the road, from one crawl to the other: how many pages, what happened and to which ones. */
@Component({
  selector: 'li[appLeg]',
  imports: [LegDrawing, PageButton, Pairs, UrlText],
  template: `
    <div class="leg-n">
      <b>{{ number() }}</b><span>{{ under() }}</span>
    </div>
    <div class="leg-d"><svg [appLegDrawing]="appLeg()" [mark]="mark()"></svg></div>
    <div class="leg-t">
      <h3>{{ heading() }}</h3>
      @if (text()) {
        <p>{{ text() }}</p>
      }
      @if (urls().length) {
        <ul class="moves">
          @for (url of urls().slice(0, shown()); track url.u) {
            <li>
              @if (pageOf().get(url.u); as page) {
                <span><button type="button" [appPage]="page.i"></button></span>
              } @else {
                <span class="u" [appUrl]="short(url.u)"></span>
              }
              <dl [appPairs]="url" [origin]="origin()"></dl>
            </li>
          }
        </ul>
        @if (urls().length > first) {
          <p>
            @if (left()) {
              <button type="button" class="linkbtn" (click)="shown.set(shown() + more)">
                {{
                  shown() === first && left() <= more
                    ? w().changes.seeAll(urls().length)
                    : c().showMore(left() < more ? left() : more)
                }}
              </button>
            } @else {
              <button type="button" class="linkbtn" (click)="shown.set(first)">
                {{ w().changes.fewer }}
              </button>
            }
          </p>
        }
      }
    </div>
  `,
  host: { class: 'leg' },
})
export class Leg {
  readonly appLeg = input.required<LegKind>();
  readonly mark = input<Mark>('broken');
  readonly number = input.required<string>();
  readonly under = input.required<string>();
  readonly heading = input.required<string>();
  readonly text = input('');
  readonly urls = input<ChangedUrl[]>([]);
  readonly origin = input('');
  /** The URLs that are in the open crawl: they have a sheet. */
  readonly pageOf = input<ReadonlyMap<string, { i: number }>>(new Map());

  protected readonly first = FIRST;
  protected readonly more = MORE;
  protected readonly c = inject(Words).c;
  protected readonly w = inject(Words).w;
  protected readonly shown = linkedSignal({ source: this.urls, computation: () => FIRST });
  protected readonly left = computed(() => Math.max(0, this.urls().length - this.shown()));

  protected short(url: string): string {
    return shortUrl(this.origin(), url);
  }
}
