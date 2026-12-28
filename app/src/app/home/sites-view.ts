import { Injectable, signal } from '@angular/core';
import { Site } from '../core/crawls';

export type SiteOrder = 'last' | 'errors' | 'name';

/** With more sites than these there is a box to search among them. */
export const MANY_SITES = 8;

/** How the list of sites was left, for when somebody comes back to it. */
@Injectable({ providedIn: 'root' })
export class SitesView {
  readonly search = signal('');
  readonly order = signal<SiteOrder>('last');
  /** The sites with all their crawls in sight. */
  readonly open = signal<ReadonlySet<string>>(new Set());

  toggle(site: string): void {
    const open = new Set(this.open());
    if (!open.delete(site)) open.add(site);
    this.open.set(open);
  }
}

/** The sites whose name has this text, in this order. What counts is the last crawl of each one. */
export function sitesToShow(sites: readonly Site[], search: string, order: SiteOrder): Site[] {
  const text = search.trim().toLowerCase();
  const started = (site: Site) => Date.parse(site.crawls[0].started);
  const errors = (site: Site) => site.crawls[0].summary.errors;
  const byName = (a: Site, b: Site) => (a.name < b.name ? -1 : 1);
  return sites
    .filter((site) => site.name.toLowerCase().includes(text))
    .sort((a, b) => {
      if (order === 'last') return started(b) - started(a) || byName(a, b);
      if (order === 'errors') return errors(b) - errors(a) || byName(a, b);
      return byName(a, b);
    });
}
