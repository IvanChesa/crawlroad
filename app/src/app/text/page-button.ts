import { Component, computed, inject, input } from '@angular/core';
import { OpenCrawl } from '../core/open-crawl';
import { ListName, Sheet } from '../core/sheet';
import { UrlText } from './text';

/** A URL of the crawl. Pressing it opens its sheet. */
@Component({
  selector: 'button[appPage]',
  imports: [UrlText],
  template: '<span [appUrl]="path()"></span>',
  host: {
    class: 'url',
    '[attr.data-page]': 'appPage()',
    // Without the points where the line can break, that a screen reader may read as spaces.
    '[attr.aria-label]': 'path()',
    '(click)': 'open()',
  },
})
export class PageButton {
  readonly appPage = input.required<number>();
  /** The list that it is part of, for the sheet to go through it. */
  readonly list = input<readonly number[]>();
  readonly listName = input<ListName>('');
  readonly isInSheet = input(false);

  private readonly crawl = inject(OpenCrawl).any;
  private readonly sheet = inject(Sheet);
  protected readonly path = computed(() => this.crawl()?.pages[this.appPage()]?.path ?? '');

  protected open(): void {
    if (this.isInSheet()) this.sheet.follow(this.appPage());
    else this.sheet.open(this.appPage(), this.list(), this.listName());
  }
}
