import { Component, computed, effect, inject, input, signal, untracked } from '@angular/core';
import { Title } from '@angular/platform-browser';
import { RouterLink, RouterOutlet } from '@angular/router';
import { ApiError } from '../core/api';
import { Crawls } from '../core/crawls';
import { Focus, Heading } from '../core/focus';
import { Live } from '../core/live';
import { Notices } from '../core/notices';
import { OpenCrawl } from '../core/open-crawl';
import { Place } from '../core/place';
import { SheetPanel } from '../sheet/sheet-panel';
import { capital, when } from '../words/dates';
import { Words } from '../words/words';
import { Strip } from './strip';

/** A kept crawl: its strip, the box that is open and the sheet of a URL. */
@Component({
  selector: 'app-crawl-page',
  imports: [Heading, RouterLink, RouterOutlet, SheetPanel, Strip],
  templateUrl: './crawl-page.html',
  host: { class: 'holder' },
})
export class CrawlPage {
  /** From the address. */
  readonly id = input.required<string>();

  protected readonly open = inject(OpenCrawl);
  protected readonly place = inject(Place).now;
  private readonly crawls = inject(Crawls);
  private readonly focus = inject(Focus);
  private readonly live = inject(Live);
  private readonly notices = inject(Notices);
  private readonly title = inject(Title);
  private readonly words = inject(Words);
  protected readonly w = this.words.w;

  protected readonly failed = signal<{ isGone: boolean; why: string } | null>(null);
  protected readonly isReady = computed(() => this.open.finished()?.id === this.id());

  constructor() {
    effect(() => {
      const [id, lang] = [this.id(), this.words.lang()];
      // Without the program it is tried again when it is back.
      const isGone = this.live.isGone();
      untracked(() => {
        if (!isGone || !this.isReady()) void this.read(id, lang);
      });
    });
    effect(() => {
      const crawl = this.open.finished();
      if (!crawl || crawl.id !== this.id()) return;
      const date = capital(when(crawl.data.started, this.words.lang()));
      this.title.setTitle(`${crawl.host}, ${date}. Crawlroad`);
    });
  }

  protected retry(): void {
    void this.read(this.id(), this.words.lang());
  }

  private async read(id: string, lang: 'en' | 'es'): Promise<void> {
    this.failed.set(null);
    try {
      const crawl = await this.open.read(id, lang);
      if (id !== this.id() || lang !== this.words.lang()) return;
      this.open.show(crawl);
    } catch (error) {
      if (id !== this.id() || this.isReady()) return;
      this.open.clear();
      const isGone = error instanceof ApiError && error.code === 'no_crawl';
      this.failed.set({ isGone, why: this.notices.reason(error) });
      if (isGone) void this.crawls.ask();
      this.focus.want();
    }
  }
}
