import { Injectable, computed, inject, signal } from '@angular/core';
import { Crawl, FinishedCrawl, finishedCrawl } from '../model/crawl';
import { Api } from './api';
import { CrawlData, Lang } from './api-types';
import { Crawls } from './crawls';

const KEPT_IN_MEMORY = 3;

/** The crawl that is on screen, for everything that draws a part of it. */
@Injectable({ providedIn: 'root' })
export class OpenCrawl {
  private readonly api = inject(Api);
  private readonly crawls = inject(Crawls);

  /** Any crawl: also the one that runs. */
  readonly any = signal<Crawl | null>(null);
  /** The same one, if it ended. */
  readonly finished = signal<FinishedCrawl | null>(null);

  /** What the list says of it: the note, what has been looked at, how it is repeated. */
  readonly kept = computed(() => {
    const id = this.finished()?.id;
    return id ? this.crawls.get(id) : undefined;
  });
  /** The crawl that has just ended while somebody was watching it. */
  readonly justEnded = signal('');
  /** There is another crawl of the same site. */
  readonly canCompare = computed(() => {
    const kept = this.kept();
    return !!kept && this.crawls.siblings(kept).length > 1;
  });
  readonly lookedAt = computed(() => new Set(this.kept()?.looked_at));

  private readonly memory = new Map<string, FinishedCrawl>();

  /** The data of a crawl never changes: once read, it is kept while it is one of the last ones. */
  async read(id: string, lang: Lang): Promise<FinishedCrawl> {
    const name = `${id} ${lang}`;
    let crawl = this.memory.get(name);
    if (!crawl) {
      const data = await this.api.get<CrawlData>(
        `/api/crawls/${encodeURIComponent(id)}/data?lang=${lang}`,
      );
      crawl = finishedCrawl(id, data);
    }
    this.memory.delete(name);
    this.memory.set(name, crawl);
    const [oldest] = this.memory.keys();
    if (this.memory.size > KEPT_IN_MEMORY) this.memory.delete(oldest);
    return crawl;
  }

  show(crawl: FinishedCrawl): void {
    this.any.set(crawl);
    this.finished.set(crawl);
  }

  showLive(crawl: Crawl): void {
    this.any.set(crawl);
    this.finished.set(null);
  }

  clear(): void {
    this.any.set(null);
    this.finished.set(null);
  }
}
