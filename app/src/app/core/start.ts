import { Injectable, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { Words } from '../words/words';
import { CrawlRequest, KeptCrawl, Missing } from './api-types';
import { Live } from './live';
import { Notices } from './notices';

/** What the form of a new crawl starts with, when it is not empty. */
export interface Draft {
  request: CrawlRequest;
  /** What was not kept of the crawl that is repeated, and has to be written again. */
  missing: Missing[];
  /** The names of its headers. */
  headers: string[];
}

/** Starting crawls, from wherever it is asked. */
@Injectable({ providedIn: 'root' })
export class Start {
  private readonly live = inject(Live);
  private readonly notices = inject(Notices);
  private readonly router = inject(Router);
  private readonly words = inject(Words);

  readonly draft = signal<Draft | null>(null);
  /** The last crawl that was asked for from this page, to try it again as it was. */
  last: CrawlRequest | null = null;

  /** Start it and go to watch it, or say that it has to wait. The errors are for whoever calls. */
  async go(request: CrawlRequest): Promise<void> {
    this.last = request;
    const answer = await this.live.start(request);
    this.draft.set(null);
    if (answer === 'started') {
      await this.router.navigateByUrl('/now/map');
    } else {
      const running = this.live.job()?.site ?? '';
      this.notices.toast(this.words.w().home.waits(running));
    }
  }

  /** The same crawl again, unless something that was not kept has to be written. */
  async repeat(crawl: KeptCrawl): Promise<void> {
    if (crawl.again.missing.length) return this.change(crawl);
    try {
      await this.go(crawl.again.options);
    } catch (error) {
      this.notices.failed(error);
    }
  }

  /** Look at the options of a crawl before repeating it. */
  async change(crawl: KeptCrawl): Promise<void> {
    const { options, missing, headers } = crawl.again;
    await this.write({ request: options, missing, headers });
  }

  /** Go to the form, with this in it. */
  async write(draft: Draft): Promise<void> {
    this.draft.set(draft);
    await this.router.navigateByUrl('/');
  }
}
