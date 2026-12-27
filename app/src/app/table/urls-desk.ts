import {
  Component,
  DestroyRef,
  ElementRef,
  afterNextRender,
  afterRenderEffect,
  computed,
  effect,
  inject,
  input,
  linkedSignal,
  signal,
  untracked,
  viewChild,
} from '@angular/core';
import { Router } from '@angular/router';
import { Files } from '../core/files';
import { Heading } from '../core/focus';
import { Live } from '../core/live';
import { OpenCrawl } from '../core/open-crawl';
import { Sheet } from '../core/sheet';
import { BackBar } from '../crawl/back-bar';
import { AnswerClass, Crawl, Mark, Page, SEVERITIES, SIGN_OF, markOf } from '../model/crawl';
import { Icon, Sign } from '../text/sign';
import { SaidText } from '../text/text';
import { UrlWords } from '../words/url-words';
import { Words } from '../words/words';
import { CellWords } from './cell-words';
import { COMPACT_UNDER, Column, ColumnKey, columnsFor, columnsToChoose } from './columns';
import { csvOf } from './csv';
import { KindFilter, Places, SeverityFilter, countAnswers, filtered, rowAfter } from './rows';
import { TableView } from './table-view';

/** Rows drawn over and under the ones in sight, for the wheel not to find a hole. */
const BESIDE = 8;
/** With fewer rows than these the new ones are added by themselves while the crawl runs. */
const SHORT = 12;

/**
 * All the URLs, to search, filter and sort. Only the rows in sight exist: with 10,000 URLs there are
 * some thirty in the page. It is also the table of the crawl that runs.
 */
@Component({
  selector: 'app-urls-desk',
  imports: [BackBar, Heading, Icon, SaidText, Sign],
  templateUrl: './urls-desk.html',
  host: { class: 'holder' },
})
export class UrlsDesk {
  /** From the address: only the URLs with this problem. */
  readonly problem = input<string>();
  /** From the route: it is the table of the crawl that runs. */
  readonly isLive = input(false);

  private readonly files = inject(Files);
  private readonly live = inject(Live);
  private readonly open = inject(OpenCrawl);
  private readonly router = inject(Router);
  private readonly sheet = inject(Sheet);
  protected readonly view = inject(TableView);
  protected readonly cells = inject(CellWords);
  protected readonly urlWords = inject(UrlWords);
  private readonly words = inject(Words);
  protected readonly t = this.words.t;
  protected readonly w = this.words.w;

  protected readonly crawl = computed(
    () => (this.isLive() ? (this.live.job(), this.live.crawl) : this.open.finished()) as Crawl,
  );
  /** The checks that can be chosen as a filter. */
  protected readonly rules = computed(() =>
    this.isLive() ? [] : (this.open.finished()?.found ?? []).filter((rule) => rule.pages.length),
  );
  protected readonly rule = computed(() =>
    this.rules().find((rule) => rule.code === this.problem()),
  );

  // ---------------------------------------------------------------- which rows

  /** While it crawls, the rows do not move under the pointer: this is how many of them are shown. */
  private readonly taken = linkedSignal({
    source: this.crawl,
    computation: (crawl) => crawl.pages.length,
  });
  protected readonly news = computed(() =>
    this.isLive() ? Math.max(0, this.live.count() - this.taken()) : 0,
  );
  private readonly pages = computed(() => {
    const { pages } = this.crawl();
    return this.isLive() ? pages.slice(0, this.taken()) : pages;
  });
  private readonly places = computed(() => new Places(this.pages(), this.words.lang()));

  private readonly matching = computed(() => {
    const rule = this.rule();
    return filtered(this.pages(), {
      text: this.view.text(),
      kind: this.view.kind(),
      severity: rule || this.isLive() ? 'any' : this.view.severity(),
      only: rule ? new Set(rule.pages) : null,
    });
  });
  protected readonly rows = computed(() => {
    const answer = this.view.answer();
    const rows = this.matching();
    return this.places().sort(
      answer === 'all' ? rows : rows.filter((p) => p.cls === answer),
      this.view.order(),
    );
  });
  protected readonly chips = computed(() => {
    const counts = countAnswers(this.matching());
    const { groups } = this.t().lenses.response;
    const chosen = this.view.answer();
    const all = { key: 'all' as const, label: this.t().all, n: this.matching().length };
    const each = (Object.keys(groups) as AnswerClass[]).map((key) => ({
      key,
      label: groups[key].label,
      n: counts[key],
    }));
    return [all, ...each.filter(({ key, n }) => n || key === chosen)];
  });
  protected readonly kinds = computed<KindFilter[]>(() => [
    'all',
    'page',
    'file',
    ...(this.pages().some((p) => p.x) ? (['ext'] as const) : []),
  ]);
  protected readonly severities: readonly SeverityFilter[] = ['any', 'err', 'warn', 'note', 'none'];
  protected readonly isFiltered = computed(
    () =>
      !!this.view.text() ||
      this.view.answer() !== 'all' ||
      this.view.kind() !== 'all' ||
      (!this.isLive() && this.view.severity() !== 'any') ||
      !!this.rule(),
  );
  protected readonly status = computed(() => {
    const words = this.w().table;
    const n = this.rows().length;
    if (!n) return this.t().pageHtml.empty;
    const { by, direction } = this.view.order();
    const shown = words.shown(n, this.pages().length);
    if (by === 'arrival') return `${shown}, ${words.asTheyCame}.`;
    const column = this.cells.column(by);
    const label = by === 'url' ? column.label : column.label.toLowerCase();
    return `${shown}, ${words.sortedBy(label, direction > 0 ? column.asc : column.desc)}.`;
  });

  // ---------------------------------------------------------------- which part is in sight

  private readonly grid = viewChild.required<ElementRef<HTMLElement>>('grid');
  private readonly head = viewChild.required<ElementRef<HTMLElement>>('head');
  private readonly rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
  private readonly size = signal({ width: 0, height: 0 });
  private readonly top = signal(0);

  protected readonly room = computed(() => this.size().width / this.rem);
  protected readonly isCompact = computed(() => this.room() < COMPACT_UNDER);
  protected readonly columns = computed(() =>
    columnsFor(this.room(), this.view.columns(), this.isLive()),
  );
  protected readonly choices = computed(() => columnsToChoose(this.isLive()));
  protected readonly widths = computed(() => {
    if (this.isCompact()) return `minmax(0, 1fr) 6rem${this.isLive() ? '' : ' 5.8rem'}`;
    return this.columns()
      .map((column) => column.width)
      .join(' ');
  });
  /** Under this width the table scrolls sideways. */
  protected readonly least = computed(() => {
    if (this.isCompact()) return '0px';
    const least = (column: Column) => parseFloat(column.width.replace('minmax(', ''));
    return `${this.columns().reduce((n, column) => n + least(column), 4.5)}rem`;
  });
  protected readonly rowHeight = computed(() =>
    Math.round((this.isCompact() ? 4.1 : 2.5) * this.rem),
  );
  private readonly span = computed(
    () => {
      const [row, top, { height }] = [this.rowHeight(), this.top(), this.size()];
      return {
        from: Math.max(0, Math.floor(top / row) - BESIDE),
        to: Math.min(this.rows().length, Math.ceil((top + height) / row) + BESIDE),
      };
    },
    { equal: (a, b) => a.from === b.from && a.to === b.to },
  );
  protected readonly inSight = computed(() => {
    const { from, to } = this.span();
    return this.rows()
      .slice(from, to)
      .map((page, i) => ({ page, at: from + i }));
  });

  /** The row that the keyboard has marked. */
  protected readonly at = signal(0);
  /** The one that a screen reader is told about. It has to exist. */
  protected readonly active = computed(() => {
    const { from, to } = this.span();
    return this.at() >= from && this.at() < to ? `row-${this.at()}` : null;
  });
  protected readonly inSheet = this.sheet.page;

  constructor() {
    effect(() => {
      const { host } = this.crawl();
      untracked(() => this.view.enter(host, this.isLive()));
    });
    // A search or another order start from the top.
    effect(() => {
      this.view.text();
      this.view.answer();
      this.view.kind();
      this.view.severity();
      this.view.order();
      this.rule();
      this.crawl();
      untracked(() => {
        this.at.set(0);
        this.taken.set(this.crawl().pages.length);
        this.grid().nativeElement.scrollTop = 0;
      });
    });
    effect(() => {
      if (!this.news()) return;
      const isInUse = this.grid().nativeElement.matches(':focus-within');
      if (untracked(this.rows).length < SHORT && !isInUse) untracked(() => this.showNews());
    });
    // Going through the list from the sheet, the table goes with it.
    afterRenderEffect(() => {
      const now = this.sheet.now();
      if (now?.name !== 'table') return;
      untracked(() => {
        const at = this.rows().findIndex((p) => p.i === now.list[now.at]);
        if (at >= 0 && at !== this.at()) this.mark(at);
      });
    });

    const watch = new ResizeObserver(() => this.measure());
    afterNextRender(() => watch.observe(this.grid().nativeElement));
    inject(DestroyRef).onDestroy(() => watch.disconnect());
  }

  private measure(): void {
    const { clientWidth: width, clientHeight: height } = this.grid().nativeElement;
    this.size.set({ width, height });
  }

  protected scrolled(): void {
    this.top.set(this.grid().nativeElement.scrollTop);
  }

  protected showNews(): void {
    this.taken.set(this.live.count());
  }

  // ---------------------------------------------------------------- what is chosen

  protected chooseProblem(value: string): void {
    const isSeverity = (this.severities as readonly string[]).includes(value);
    this.view.severity.set(isSeverity ? (value as SeverityFilter) : 'any');
    this.filterBy(isSeverity ? null : value);
  }

  protected chooseKind(value: string): void {
    this.view.kind.set(value as KindFilter);
  }

  protected chooseColumn(key: ColumnKey, isOn: boolean): void {
    const chosen = new Set(this.columns().map((column) => column.key));
    if (isOn) chosen.add(key);
    else chosen.delete(key);
    this.view.columns.set(chosen);
  }

  protected fold(event: Event, menu: HTMLDetailsElement): void {
    if (!menu.open) return;
    // The Escape key is also for the sheet, and it closes one thing each time.
    event.stopPropagation();
    menu.open = false;
    menu.querySelector('summary')?.focus();
  }

  protected isShown(key: ColumnKey): boolean {
    return this.columns().some((column) => column.key === key);
  }

  protected sortBy(column: Column): void {
    const { by, direction } = this.view.order();
    this.view.order.set({
      by: column.key,
      direction: by === column.key ? (direction > 0 ? -1 : 1) : (column.first ?? 1),
    });
  }

  protected directionOf(key: ColumnKey): 'ascending' | 'descending' | null {
    const { by, direction } = this.view.order();
    if (by !== key) return null;
    return direction > 0 ? 'ascending' : 'descending';
  }

  protected clear(): void {
    this.view.clear();
    if (this.rule()) this.filterBy(null);
  }

  private filterBy(problem: string | null): void {
    void this.router.navigate([], {
      queryParams: { problem },
      queryParamsHandling: 'merge',
      replaceUrl: true,
    });
  }

  // ---------------------------------------------------------------- the keyboard and the pointer

  protected key(event: KeyboardEvent): void {
    // The heads of the columns are buttons of their own.
    if (event.target !== this.grid().nativeElement || !this.rows().length) return;
    const aScreen = Math.max(1, Math.floor(this.space() / this.rowHeight()) - 1);
    const to = rowAfter(event.key, this.at(), this.rows().length, aScreen);
    if (to !== null) this.mark(to);
    else if (event.key === 'Enter' || event.key === ' ') this.openRow(this.at());
    else return;
    event.preventDefault();
  }

  protected openRow(at: number): void {
    const rows = this.rows();
    this.at.set(at);
    this.sheet.open(
      rows[at].i,
      rows.map((p) => p.i),
      'table',
    );
  }

  /** The height that is left for the rows, under the heads. */
  private space(): number {
    return this.size().height - this.head().nativeElement.offsetHeight;
  }

  /** Marks a row and brings it into sight. */
  private mark(at: number): void {
    this.at.set(at);
    const grid = this.grid().nativeElement;
    const height = this.rowHeight();
    const top = at * height;
    if (top < grid.scrollTop) grid.scrollTop = top;
    else if (top + height > grid.scrollTop + this.space()) {
      grid.scrollTop = top + height - this.space();
    }
    this.scrolled();
  }

  // ---------------------------------------------------------------- what the cells say

  protected signOf(p: Page): Mark {
    return markOf(p, 'response');
  }

  protected problemsOf(p: Page) {
    const n = { error: p.err, warning: p.warn, notice: p.note };
    const { num, severity: words } = this.t();
    return SEVERITIES.filter((severity) => n[severity]).map((severity) => ({
      sign: SIGN_OF[severity],
      n: num(n[severity]),
      noun: words[severity].noun(n[severity]),
    }));
  }

  /** What is told where there is no title. */
  protected instead(p: Page): string {
    return this.cells.instead(p, this.urlWords.about(this.crawl(), p));
  }

  /** The rows and the columns that are on screen, in the same order. */
  protected saveList(): void {
    const columns = this.columns();
    const rows = this.rows().map((p) => columns.map((column) => this.cells.csvCell(column, p)));
    const heads = columns.map((column) => this.cells.csvHead(column.key));
    const name = `${this.crawl().host.replace(/[^\w.-]/g, '-')} ${this.w().table.fileName}.csv`;
    this.files.saveText(csvOf([heads, ...rows]), name);
  }
}
