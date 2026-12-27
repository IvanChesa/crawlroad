import { Component, computed, inject, input, linkedSignal } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { Comparisons } from '../core/comparisons';
import { Crawls } from '../core/crawls';
import { Heading } from '../core/focus';
import { Notices } from '../core/notices';
import { OpenCrawl } from '../core/open-crawl';
import { Sheet } from '../core/sheet';
import { store } from '../core/store';
import { Fate } from '../model/comparison';
import { FinishedCrawl, Rule, SIGN_OF } from '../model/crawl';
import { Detail } from '../text/detail';
import { PageButton } from '../text/page-button';
import { Icon, Sign } from '../text/sign';
import { RichText, UrlText } from '../text/text';
import { capital, when } from '../words/dates';
import { Words } from '../words/words';
import { BackBar } from './back-bar';
import { boxesOf } from './boxes';

const FIRST = 40;
const MORE = 200;

/** A problem: what it is, how it is fixed and where it is. */
@Component({
  selector: 'app-problem-desk',
  imports: [BackBar, Detail, Heading, Icon, PageButton, RichText, RouterLink, Sign, UrlText],
  templateUrl: './problem-desk.html',
  host: { class: 'holder' },
})
export class ProblemDesk {
  /** From the address: the code of the check. */
  readonly code = input.required<string>();

  private readonly comparisons = inject(Comparisons);
  private readonly crawls = inject(Crawls);
  private readonly notices = inject(Notices);
  private readonly open = inject(OpenCrawl);
  private readonly router = inject(Router);
  private readonly sheet = inject(Sheet);
  private readonly words = inject(Words);
  protected readonly t = this.words.t;
  protected readonly w = this.words.w;

  protected readonly crawl = computed(() => this.open.finished() as FinishedCrawl);
  protected readonly rule = computed(() =>
    this.crawl().found.find((rule) => rule.code === this.code()),
  );
  /** What happened to it since the crawl before. */
  protected readonly since = computed(() => {
    const comparison = this.comparisons.before();
    const fate = (fates: Fate[] = []) => fates.find((fate) => fate.code === this.code());
    const [fresh, solved] = [fate(comparison?.fresh), fate(comparison?.solved)];
    if (!comparison || !(fresh || solved)) return { text: '', fresh: undefined };
    const date = when(comparison.data.was.started, this.words.lang());
    return {
      text: this.w().problem.since(date, fresh?.count ?? 0, solved?.count ?? 0),
      fresh: fresh?.urls,
    };
  });
  protected readonly isLookedAt = computed(() => this.open.lookedAt().has(this.code()));
  protected readonly sign = computed(() => SIGN_OF[this.rule()?.severity ?? 'notice']);
  protected readonly kind = computed(() =>
    capital(this.t().severity[this.rule()?.severity ?? 'notice'].noun(1)),
  );
  /** When most of the pages have it, it usually is one thing to fix and not many. */
  protected readonly isWidespread = computed(() => {
    const n = this.rule()?.pages.length ?? 0;
    return n >= 10 && n >= this.crawl().htmlPages * 0.8;
  });

  /** The boxes before and after this one. */
  protected readonly beside = computed(() => {
    const boxes = boxesOf(this.crawl(), this.open.canCompare());
    const at = boxes.indexOf(`problem/${this.code()}`);
    const link = (box: string | undefined) =>
      box ? ['/crawl', this.crawl().id, ...box.split('/')] : null;
    return { before: link(boxes[at - 1]), after: link(boxes[at + 1]) };
  });

  protected readonly shown = linkedSignal({ source: this.code, computation: () => FIRST });
  protected readonly rows = computed(() => this.rule()?.rows.slice(0, this.shown()) ?? []);
  protected readonly left = computed(() => (this.rule()?.rows.length ?? 0) - this.rows().length);
  protected readonly nextLot = computed(() => Math.min(MORE, this.left()));
  /** The URL whose sheet is open next to the list. */
  protected readonly inSheet = this.sheet.page;

  protected isExplained = store.get('explain') !== 'no';

  protected foldExplanation(event: Event): void {
    this.isExplained = (event.target as HTMLDetailsElement).open;
    store.set('explain', this.isExplained ? 'yes' : 'no');
  }

  protected showMore(): void {
    this.shown.update((n) => n + MORE);
  }

  protected async copyTask(rule: Rule): Promise<void> {
    await this.notices.copy(this.taskText(rule), this.w().problem.taskCopied);
  }

  protected async copyUrls(rule: Rule): Promise<void> {
    const urls = rule.pages.map((i) => this.crawl().pages[i].u);
    await this.notices.copy(urls.join('\n'), this.t().copied(urls.length));
  }

  /** Write down that it has been looked at, and go to the next one that nobody has. */
  protected async look(): Promise<void> {
    const crawl = this.crawl();
    const code = this.code();
    const wasLookedAt = this.isLookedAt();
    const waiting = crawl.found.filter(
      (rule) => rule.code === code || !this.open.lookedAt().has(rule.code),
    );
    try {
      await this.crawls.look(crawl.id, code, !wasLookedAt);
    } catch (error) {
      return this.notices.failed(error);
    }
    if (wasLookedAt) return this.notices.say(this.w().problem.leftAgain);

    const at = waiting.findIndex((rule) => rule.code === code);
    const next = waiting[at + 1] ?? waiting.find((rule) => rule.code !== code);
    this.notices.say(this.w().problem.left(waiting.length - 1));
    await this.router.navigate([
      '/crawl',
      crawl.id,
      ...(next ? ['problem', next.code] : ['finish']),
    ]);
  }

  /** Ready to paste in a message or in a list of tasks. */
  private taskText(rule: Rule): string {
    const plain = (text: string) => text.replaceAll('`', '');
    const urls = rule.pages.map((i) => `- ${this.crawl().pages[i].u}`);
    const parts = [
      `${plain(rule.title)} (${this.t().urls(urls.length)})`,
      plain(rule.meaning),
      `${this.t().howToFix}: ${plain(rule.fix)}`,
      urls.join('\n'),
    ];
    return `${parts.join('\n\n')}\n`;
  }
}
