import { Injectable, signal } from '@angular/core';
import { AnswerClass } from '../model/crawl';
import { ColumnKey } from './columns';
import { KindFilter, Order, SeverityFilter } from './rows';

const FIRST_ORDER: Order = { by: 'issues', direction: -1 };

/** How the table was left. It is kept while the page is open, for the crawls of the same site. */
@Injectable({ providedIn: 'root' })
export class TableView {
  private host = '';

  readonly text = signal('');
  readonly answer = signal<AnswerClass | 'all'>('all');
  readonly kind = signal<KindFilter>('all');
  /** The severity of the problems. One check goes in the address: `?problem=no-title`. */
  readonly severity = signal<SeverityFilter>('any');
  readonly order = signal<Order>(FIRST_ORDER);
  /** The columns chosen by hand. Until then, the ones that fit. */
  readonly columns = signal<ReadonlySet<ColumnKey> | null>(null);

  /** The filters of a site say nothing in another one. */
  enter(host: string, isLive: boolean): void {
    if (host !== this.host) this.clear();
    this.host = host;
    const { by } = this.order();
    if (isLive && by === 'issues') this.order.set({ by: 'arrival', direction: 1 });
    if (!isLive && by === 'arrival') this.order.set(FIRST_ORDER);
  }

  clear(): void {
    this.text.set('');
    this.answer.set('all');
    this.kind.set('all');
    this.severity.set('any');
  }
}
