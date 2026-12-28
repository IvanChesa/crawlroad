import { Component, computed, inject } from '@angular/core';
import { CrawlRequest, JobTold, Shut } from '../core/api-types';
import { BackBar } from '../crawl/back-bar';
import { Heading } from '../core/focus';
import { Live } from '../core/live';
import { Notices } from '../core/notices';
import { Start } from '../core/start';
import { SIGNS } from '../text/sign';
import { RichText } from '../text/text';
import { Words } from '../words/words';

interface Told {
  title: string;
  text: string;
  todo: string[];
  /** Something to copy, under the first thing to try. */
  code?: string;
  note?: string;
  mark: 'broken' | 'blocked';
  /** The site where this one leads. */
  other?: string;
}

/** A site that did not let the crawl start: why, and what can be tried. */
@Component({
  selector: 'app-shut-desk',
  imports: [BackBar, Heading, RichText],
  templateUrl: './shut-desk.html',
})
export class ShutDesk {
  private readonly live = inject(Live);
  private readonly notices = inject(Notices);
  private readonly start = inject(Start);
  private readonly words = inject(Words);
  protected readonly w = this.words.w;
  protected readonly signs = SIGNS;

  protected readonly told = computed<Told | null>(() => {
    const [job, outcome] = [this.live.job(), this.live.outcome()];
    if (!job || (outcome?.kind !== 'shut' && outcome?.kind !== 'failed')) return null;
    if (outcome.kind === 'shut') return this.shut(job, outcome);
    return {
      title: this.w().shut.failed(job.site),
      text: `${this.words.of(outcome.error.message)} ${this.w().shut.failedNotKept}`,
      todo: [],
      mark: 'broken',
    };
  });
  protected readonly exact = computed(() => {
    const outcome = this.live.outcome();
    if (outcome?.kind === 'failed') return outcome.error.detail ?? '';
    return outcome?.kind === 'shut' && outcome.error ? this.words.of(outcome.error) : '';
  });

  private shut({ site, settings }: JobTold, outcome: Shut): Told {
    const w = this.w().shut;
    const mark = outcome.why === 'robots' ? 'blocked' : 'broken';
    const status = this.statusOf(outcome.status);
    switch (outcome.why) {
      case 'timed_out': {
        const { title, text, todo } = w.timed_out;
        return { title: title(site), text: text(settings.timeout_secs), todo, mark };
      }
      case 'status': {
        // Only these ones say that somebody is not let in. The rest are pages that do not work.
        const isClosed = [401, 403, 407, 429, 503].includes(outcome.status ?? 0);
        if (!isClosed) {
          return {
            title: w.error.title(site),
            text: w.error.text(status),
            todo: w.error.todo,
            mark,
          };
        }
        const { title, text, todo, note } = w.status;
        return {
          title: title(site),
          text: text(status),
          todo,
          note,
          mark,
          code: settings.user_agent,
        };
      }
      case 'elsewhere': {
        const { title, text, todo } = w.elsewhere;
        const other =
          outcome.to && URL.canParse(outcome.to) ? new URL(outcome.to).origin : undefined;
        return { title: title(site), text: text(outcome.to ?? ''), todo, mark, other };
      }
      case 'not_a_page':
        return { ...w.not_a_page, mark };
      default: {
        const { title, text, todo } = w[outcome.why];
        const isAnswerless = ['refused', 'cut', 'no_answer'].includes(outcome.why);
        return {
          title: title(site),
          text,
          todo: isAnswerless ? [w.openInBrowser, ...todo] : todo,
          mark,
        };
      }
    }
  }

  /** "403 (Forbidden)" */
  private statusOf(status: number | null): string {
    const reason = (this.words.t().reasons as Record<number, string>)[status ?? 0];
    return reason ? `${status} (${reason})` : String(status ?? '');
  }

  protected siteOf(address: string): string {
    return new URL(address).host;
  }

  /** The same again. If the page was reloaded, what it was is only known by its address. */
  protected async again(): Promise<void> {
    if (!this.start.last) return this.change();
    await this.crawl(this.start.last);
  }

  protected async crawlOther(address: string): Promise<void> {
    await this.crawl({ ...this.start.last, address });
  }

  protected async change(): Promise<void> {
    const request = this.start.last ?? { address: this.live.job()?.address ?? '' };
    await this.start.write({ request, missing: [], headers: [] });
  }

  private async crawl(request: CrawlRequest): Promise<void> {
    try {
      await this.start.go(request);
    } catch (error) {
      this.notices.failed(error);
    }
  }
}
