import { NgTemplateOutlet } from '@angular/common';
import { Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Place } from '../core/place';
import { Mark } from '../model/crawl';
import { RichText } from '../text/text';
import { Icon } from '../text/sign';
import { Words } from '../words/words';
import { Drawing } from './drawing';

/** A box of the strip. With `to` it is a link to its part of the crawl; without it, it only tells. */
@Component({
  selector: 'li[appBox]',
  imports: [Drawing, Icon, NgTemplateOutlet, RichText, RouterLink],
  template: `
    <ng-template #inside>
      <span class="box-n" [class.is-long]="number().length > 4">{{ number() }}</span>
      <span class="box-d">
        @if (draw(); as draw) {
          <svg [appDrawing]="draw"></svg>
        }
      </span>
      <span class="box-t">
        @if (heading()) {
          <b [appRich]="heading()"></b>
        }
        @if (sub() || isDone()) {
          <small>
            @if (sub()) {
              <span>{{ sub() }}</span>
            }
            @if (isDone()) {
              <span class="done"><svg appIcon="tick"></svg>{{ w().strip.lookedAt }}</span>
            }
          </small>
        }
      </span>
    </ng-template>
    @if (to(); as to) {
      <a
        class="box"
        [class]="road()"
        [class.is-open]="isOpen()"
        [attr.aria-current]="isOpen() || null"
        [routerLink]="base().concat(to.split('/'))"
        [queryParams]="query()"
      >
        <ng-container [ngTemplateOutlet]="inside" />
      </a>
    } @else {
      <div class="box" [class]="road()"><ng-container [ngTemplateOutlet]="inside" /></div>
    }
  `,
})
export class Box {
  /** The box, as in its address: `problem/broken-page`. */
  readonly to = input<string>();
  readonly query = input<Record<string, string>>();
  readonly number = input('');
  readonly draw = input<'start' | 'posts' | 'fork' | 'end' | Mark>();
  readonly heading = input('');
  readonly sub = input('');
  /** Its stretch of road is solid when somebody has looked at it. */
  readonly isSeen = input(false);
  /** It is a problem that somebody has looked at. */
  readonly isDone = input(false);
  /** Where the road starts or ends. */
  readonly end = input<'first' | 'last' | ''>('');

  protected readonly w = inject(Words).w;
  private readonly place = inject(Place).now;

  protected readonly base = computed(() =>
    this.place().screen === 'live' ? ['/now'] : ['/crawl', this.place().id],
  );
  protected readonly isOpen = computed(() => this.to() === this.place().box);
  protected readonly road = computed(
    () => `${this.isSeen() ? 'is-seen' : 'is-ahead'}${this.end() ? ` is-${this.end()}` : ''}`,
  );
}
