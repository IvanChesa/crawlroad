import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { Api } from './api';
import { KeptCrawl, Listing } from './api-types';
import { Live } from './live';

/** A site and its crawls, the last one first. */
export interface Site {
  name: string;
  crawls: KeptCrawl[];
}

/** The kept crawls. The program says when to ask for them again. */
@Injectable({ providedIn: 'root' })
export class Crawls {
  private readonly api = inject(Api);
  private readonly live = inject(Live);

  /** `null` until the first time that they come. */
  readonly listing = signal<Listing | null>(null);

  readonly sites = computed<Site[]>(() => {
    const sites = new Map<string, Site>();
    for (const crawl of this.listing()?.crawls ?? []) {
      const site = sites.get(crawl.site) ?? { name: crawl.site, crawls: [] };
      site.crawls.push(crawl);
      sites.set(crawl.site, site);
    }
    return [...sites.values()];
  });

  private asked = 0;

  constructor() {
    effect(() => {
      if (this.live.crawlsVersion()) untracked(() => void this.ask());
    });
  }

  async ask(): Promise<void> {
    const mine = ++this.asked;
    try {
      const listing = await this.api.get<Listing>('/api/crawls');
      // Only the last one that was asked for counts.
      if (mine === this.asked) this.listing.set(listing);
    } catch {
      // If the program is not there, the stream says it.
    }
  }

  get(id: string): KeptCrawl | undefined {
    return this.listing()?.crawls.find((crawl) => crawl.id === id);
  }

  /** The crawls of the same site, this one included. */
  siblings(crawl: KeptCrawl): KeptCrawl[] {
    return this.listing()?.crawls.filter((other) => other.site === crawl.site) ?? [];
  }

  /** Write down that a problem has been looked at, or that it has not. */
  async look(id: string, code: string, isLookedAt: boolean): Promise<void> {
    await this.edit(id, { looked_at: { [code]: isLookedAt } });
  }

  async note(id: string, note: string): Promise<void> {
    await this.edit(id, { note });
  }

  private async edit(id: string, body: object): Promise<void> {
    type Notes = Pick<KeptCrawl, 'note' | 'looked_at'>;
    const notes = await this.api.patch<Notes>(`/api/crawls/${id}`, body);
    this.listing.update(
      (listing) =>
        listing && {
          ...listing,
          crawls: listing.crawls.map((crawl) => (crawl.id === id ? { ...crawl, ...notes } : crawl)),
        },
    );
  }

  async delete(id: string, forever = false): Promise<void> {
    await this.api.delete(`/api/crawls/${id}${forever ? '?forever=yes' : ''}`);
    await this.ask();
  }

  /** A crawl made on the command line. */
  async add(file: Blob): Promise<string> {
    const { crawl } = await this.api.upload<{ crawl: string }>('/api/crawls', file);
    await this.ask();
    return crawl;
  }
}
