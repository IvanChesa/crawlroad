import { Component, computed, inject, input } from '@angular/core';
import { IssueRow, Piece } from '../core/api-types';
import { OpenCrawl } from '../core/open-crawl';
import { shortUrl } from '../model/crawl';
import { PageButton } from './page-button';
import { SaidText, UrlText } from './text';

/**
 * The detail of a problem on a URL: our words, the URLs that it names, linked to their sheets, and
 * words of the page.
 */
@Component({
  selector: '[appDetail]',
  imports: [PageButton, SaidText, UrlText],
  template: `
    @for (piece of pieces(); track $index) {
      @if (piece.page !== undefined) {
        <button type="button" [appPage]="piece.page" [isInSheet]="isInSheet()"></button>
      } @else if (piece.url !== undefined) {
        <span class="u" [appUrl]="piece.url"></span>
      } @else if (piece.said !== undefined) {
        <bdi [appSaid]="piece.said" [by]="page()"></bdi>
      } @else {
        <ng-container>{{ piece.text }}</ng-container>
      }
    }
  `,
  host: { class: 'detail' },
})
export class Detail {
  readonly appDetail = input.required<IssueRow>();
  readonly isInSheet = input(false);
  private readonly crawl = inject(OpenCrawl).any;

  protected readonly page = computed(() => this.crawl()?.pages[this.appDetail()[1]]);
  protected readonly pieces = computed(() =>
    this.appDetail()[2].map((piece) => told(piece, this.crawl()?.origin ?? '')),
  );
}

interface Told {
  page?: number;
  url?: string;
  said?: string;
  text?: string;
}

function told(piece: Piece, origin: string): Told {
  if (typeof piece === 'number') return { page: piece };
  if (typeof piece === 'string') return { text: piece };
  return Array.isArray(piece) ? { url: shortUrl(origin, piece[0]) } : { said: piece.q };
}
