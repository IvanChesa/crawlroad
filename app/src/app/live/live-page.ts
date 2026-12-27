import { Component, computed, effect, inject, untracked } from '@angular/core';
import { Title } from '@angular/platform-browser';
import { Router, RouterOutlet } from '@angular/router';
import { NoProgram } from '../core/api';
import { Crawls } from '../core/crawls';
import { Focus } from '../core/focus';
import { Live } from '../core/live';
import { Notices } from '../core/notices';
import { OpenCrawl } from '../core/open-crawl';
import { Place } from '../core/place';
import { SheetPanel } from '../sheet/sheet-panel';
import { Words } from '../words/words';
import { LiveStrip } from './live-strip';
import { ShutDesk } from './shut-desk';

const SPOKEN_MS = 15_000;

/** The crawl that runs. When it ends, the page of the kept one takes its place. */
@Component({
  selector: 'app-live-page',
  imports: [LiveStrip, RouterOutlet, SheetPanel, ShutDesk],
  template: `
    @if (live.job()) {
      <app-live-strip class="holder" />
      <main class="desk" id="desk" tabindex="-1" [class.is-urls]="place().box === 'urls'">
        @if (isShut()) {
          <app-shut-desk />
        } @else {
          <router-outlet />
        }
      </main>
      <app-sheet-panel class="dock" />
    }
  `,
  host: { class: 'holder' },
})
export class LivePage {
  protected readonly live = inject(Live);
  private readonly crawls = inject(Crawls);
  private readonly focus = inject(Focus);
  private readonly notices = inject(Notices);
  private readonly open = inject(OpenCrawl);
  protected readonly place = inject(Place).now;
  private readonly router = inject(Router);
  private readonly words = inject(Words);

  protected readonly isShut = computed(() => {
    const kind = this.live.outcome()?.kind;
    return kind === 'shut' || kind === 'failed';
  });

  constructor() {
    const title = inject(Title);
    effect(() => {
      const site = this.live.job()?.site ?? '';
      title.setTitle(`${this.words.w().live.title(site)}. Crawlroad`);
    });
    effect(() => {
      // Each crawl has its own object.
      this.live.job();
      untracked(() => this.open.showLive(this.live.crawl));
    });
    effect(() => {
      const [job, outcome, line] = [this.live.job(), this.live.outcome(), this.live.line()];
      const isClosed = line === 'closed';
      if (line !== 'open' && !(isClosed && outcome)) return;
      untracked(() => {
        // Somebody quit the program, that can keep a crawl and not show it.
        if (outcome?.kind === 'kept' && isClosed) this.leave(this.words.w().quit.kept);
        else if (outcome?.kind === 'kept') void this.goToKept(outcome.crawl);
        else if (outcome?.kind === 'thrown_away') this.leave(this.words.w().live.thrownAway);
        else if (this.isShut()) this.focus.want();
        // Nothing has been crawled since the program was opened.
        else if (!job) this.leave();
      });
    });
    let spokenAt = Date.now();
    effect(() => {
      const { done, queued } = this.live.progress();
      if (done < 2 || Date.now() - spokenAt < SPOKEN_MS) return;
      spokenAt = Date.now();
      this.notices.say(this.words.w().live.soFar(done, queued));
    });
  }

  /** The strip fills up, and nobody is moved from where they were. */
  private async goToKept(id: string): Promise<void> {
    const desk = document.getElementById('desk');
    const scroll = desk?.scrollTop ?? 0;
    // The heading takes the keyboard from the screen that goes away, and not from a dialog.
    const isElsewhere = !!document.activeElement?.closest('dialog, .dock');
    try {
      this.open.show(await this.open.read(id, this.words.lang()));
    } catch (error) {
      // It was kept because somebody quit the program.
      if (error instanceof NoProgram) return this.leave(this.words.w().quit.kept);
      // For the rest, the page of the crawl says what happens.
    }
    this.open.justEnded.set(id);
    this.focus.skipNext();
    const { box, side } = this.place();
    const half = side === 'desk' ? [box] : [];
    await this.router.navigate(['/crawl', id, ...half], { replaceUrl: true });
    requestAnimationFrame(() => {
      document.getElementById('desk')?.scrollTo(0, scroll);
      if (!isElsewhere) this.focus.want();
    });
    const summary = this.open.finished()?.data.summary;
    if (!summary) return;
    const { severity } = this.words.t();
    this.notices.say(
      this.words
        .w()
        .live.done(
          severity.error.count(summary.errors),
          severity.warning.count(summary.warnings),
          severity.notice.count(summary.notices),
        ),
    );
    await this.crawls.ask();
  }

  private leave(because = ''): void {
    if (because) this.notices.toast(because);
    void this.router.navigateByUrl('/', { replaceUrl: true });
  }
}
