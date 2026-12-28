import {
  Component,
  DestroyRef,
  ElementRef,
  afterNextRender,
  computed,
  effect,
  inject,
  input,
  linkedSignal,
  signal,
  untracked,
  viewChildren,
} from '@angular/core';
import { Notices } from '../core/notices';
import { Sheet } from '../core/sheet';
import { BandKey, Crawl, FinishedCrawl, Lens, Mark, Page } from '../model/crawl';
import { Sign } from '../text/sign';
import { RichText } from '../text/text';
import { UrlWords } from '../words/url-words';
import { Words } from '../words/words';
import { MapTip } from './map-tip';
import { Spot, drawRow, markSize, moveOnMap, roomFor } from './marks';

type Group = 'ok' | 'redirect' | 'broken' | 'blocked' | 'err' | 'warn' | 'note' | 'none';

/** The groups of the legend, for each way of marking the URLs. */
const LENSES: Record<Lens, { key: Group; mark: Mark; has: (p: Page) => boolean }[]> = {
  response: [
    { key: 'ok', mark: 'ok', has: (p) => p.cls === 'ok' },
    { key: 'redirect', mark: 'redirect', has: (p) => p.cls === 'redirect' },
    { key: 'broken', mark: 'broken', has: (p) => p.cls === 'broken' },
    { key: 'blocked', mark: 'blocked', has: (p) => p.cls === 'blocked' },
  ],
  issues: [
    { key: 'err', mark: 'broken', has: (p) => p.err > 0 },
    { key: 'warn', mark: 'warn', has: (p) => !p.err && p.warn > 0 },
    { key: 'note', mark: 'note', has: (p) => !p.err && !p.warn && p.note > 0 },
    { key: 'none', mark: 'ok', has: (p) => !p.weight },
  ],
};

/** While a crawl runs the map is drawn a few times a second, and less often when it is large. */
const LIVE_MS = 240;
const LIVE_LARGE_MS = 700;

/**
 * The depth map: a row for each number of clicks and a mark for each URL. For the keyboard and for a
 * screen reader each row is a list, and the whole map is one stop of the Tab key.
 */
@Component({
  selector: 'app-depth-map',
  imports: [MapTip, RichText, Sign],
  templateUrl: './depth-map.html',
  host: { class: 'holder', '(document:keydown.escape)': 'pointed.set(null)' },
})
export class DepthMap {
  readonly crawl = input.required<Crawl>();
  readonly lens = input<Lens>('response');
  /** How many answers there are, if the crawl is running. */
  readonly count = input<number>();
  /** Leave lit only the URLs with this problem. */
  readonly problem = input<string>();

  private readonly notices = inject(Notices);
  private readonly sheet = inject(Sheet);
  private readonly urlWords = inject(UrlWords);
  protected readonly t = inject(Words).t;

  /** The answers that are drawn, that grow in steps. */
  private readonly drawn = signal(0);
  private readonly width = signal(0);

  /** What is lit: a group of the legend, or a problem. */
  protected readonly lit = linkedSignal<
    { problem?: string; lens: Lens },
    { group?: Group; problem?: string } | null
  >({
    source: () => ({ problem: this.problem(), lens: this.lens() }),
    computation: ({ problem }, before) => {
      if (problem && (!before || before.source.problem !== problem || before.value?.problem))
        return { problem };
      return null;
    },
  });

  private readonly litPages = computed<ReadonlySet<number> | null>(() => {
    const lit = this.lit();
    this.drawn();
    if (lit?.problem) {
      const rule = this.finished()?.rules.find((r) => r.code === lit.problem);
      return rule ? new Set(rule.pages) : null;
    }
    const group = LENSES[this.lens()].find(({ key }) => key === lit?.group);
    return group ? new Set(this.crawl().pages.flatMap((p) => (group.has(p) ? [p.i] : []))) : null;
  });
  protected readonly litText = computed(() => {
    const pages = this.litPages();
    const { group, problem } = this.lit() ?? {};
    if (!pages) return '';
    if (group) return this.t().onlyGroup(this.groupWords(group).label, pages.size);
    const rule = this.finished()?.rules.find((r) => r.code === problem);
    return this.t().onlyRule(pages.size, rule?.title ?? '');
  });

  protected readonly legend = computed(() => {
    this.drawn();
    const { pages } = this.crawl();
    return LENSES[this.lens()]
      .map(({ key, mark, has }) => ({
        key,
        mark,
        label: this.groupWords(key).label,
        n: pages.reduce((n, p) => n + Number(has(p)), 0),
      }))
      .filter(({ n }) => n);
  });

  protected readonly size = computed(() => {
    const isLive = this.count() !== undefined;
    return markSize(this.width(), isLive ? roomFor(this.drawn()) : this.crawl().pages.length);
  });
  protected readonly columns = computed(() => Math.max(1, Math.floor(this.width() / this.size())));

  protected readonly rows = computed(() => {
    this.drawn();
    const t = this.t();
    const { bands, pages } = this.crawl();
    const deep = this.finished()?.data.limits.deep_clicks ?? Infinity;
    const [size, columns, lit] = [this.size(), this.columns(), this.litPages()];
    const isDeep = (key: BandKey) => typeof key === 'number' && key > deep;
    const firstDeep = bands.find((band) => isDeep(band.key));
    return bands.map((band) => ({
      ...band,
      ...this.names(band.key),
      note: this.noteOf(band.cells, pages, lit),
      deeper: band === firstDeep ? t.deeper(deep) : '',
      title: band.key === 0 ? t.startPageShort : t.urls(band.cells.length),
      paths: this.width() ? drawRow(pages, band.cells, size, columns, this.lens(), lit) : [],
      width: Math.min(band.cells.length, columns) * size,
      height: Math.ceil(band.cells.length / columns) * size,
    }));
  });

  /** Where the keyboard is in each row, and in which row. */
  private readonly places = signal<Partial<Record<BandKey, number>>>({});
  protected readonly openRow = signal<BandKey | null>(null);
  /** The mark with the pointer or with the keyboard on it. */
  protected readonly pointed = signal<(Spot & { byKeyboard: boolean }) | null>(null);
  protected readonly tip = signal<{ x: number; y: number; size: number } | null>(null);
  protected readonly pointedPage = computed(() => {
    const spot = this.pointed();
    const cell = spot ? this.rows()[spot.row]?.cells[spot.at] : undefined;
    return cell === undefined ? null : this.crawl().pages[cell];
  });

  protected readonly floor = Math.floor;
  protected readonly isText = (key: BandKey) => typeof key !== 'number';

  private readonly lists = viewChildren<ElementRef<HTMLElement>>('list');
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;

  constructor() {
    let timer: ReturnType<typeof setTimeout> | undefined;
    effect(() => {
      const count = this.count() ?? 0;
      untracked(() => {
        // A new crawl starts again from nothing.
        if (!this.drawn() || count < this.drawn()) return this.drawn.set(count);
        timer ??= setTimeout(
          () => {
            timer = undefined;
            this.drawn.set(this.count() ?? 0);
          },
          count > 2000 ? LIVE_LARGE_MS : LIVE_MS,
        );
      });
    });

    const sizes = new ResizeObserver(() => this.measure());
    afterNextRender(() => {
      sizes.observe(this.host.querySelector('.roadbook') as Element);
      this.measure();
    });
    inject(DestroyRef).onDestroy(() => {
      clearTimeout(timer);
      sizes.disconnect();
    });
    // The first row comes with the first answer, and before there was nothing to measure.
    effect(() => {
      if (this.lists().length) this.measure();
    });
  }

  protected light(group: Group): void {
    this.lit.update((lit) => (lit?.group === group ? null : { group }));
    this.notices.say(this.litText() || this.t().showingAll);
  }

  protected lightAll(): void {
    this.lit.set(null);
    this.notices.say(this.t().showingAll);
  }

  protected placeOf(key: BandKey): number {
    const band = this.crawl().bands.find((other) => other.key === key);
    return Math.min(this.places()[key] ?? 0, (band?.cells.length ?? 1) - 1);
  }

  /** What a screen reader says of the mark where the keyboard is. */
  protected spoken(cell: number): string {
    const p = this.crawl().pages[cell];
    const words = this.urlWords;
    return [p.path, words.status(p), words.problems(p)].filter(Boolean).join(', ');
  }

  protected point(event: MouseEvent, row: number): void {
    const at = this.cellAt(event, row);
    const now = this.pointed();
    if (at === null) return this.leave();
    if (now?.row === row && now.at === at && !now.byKeyboard) return;
    this.pointAt({ row, at }, false);
  }

  protected leave(): void {
    if (!this.pointed()?.byKeyboard) this.pointed.set(null);
  }

  protected press(event: MouseEvent, row: number): void {
    const at = this.cellAt(event, row);
    if (at === null) return;
    this.moveTo({ row, at });
    this.open({ row, at });
  }

  protected walk(event: KeyboardEvent, row: number): void {
    const rows = this.rows();
    const now = { row, at: this.placeOf(rows[row].key) };
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      return this.open(now);
    }
    const lengths = rows.map(({ cells }) => cells.length);
    const to = moveOnMap(event.key, event.ctrlKey, now, lengths, this.columns());
    if (!to) return;
    event.preventDefault();
    this.moveTo(to);
    const list = this.lists()[to.row].nativeElement;
    if (to.row !== row) list.focus();
    this.pointAt(to, true);
    list.querySelector('.cur')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }

  private moveTo({ row, at }: Spot): void {
    const { key } = this.rows()[row];
    this.places.update((places) => ({ ...places, [key]: at }));
    this.openRow.set(key);
  }

  private open({ row, at }: Spot): void {
    this.pointed.set(null);
    const { cells } = this.rows()[row];
    this.sheet.open(cells[at], cells, 'row');
  }

  private pointAt({ row, at }: Spot, byKeyboard: boolean): void {
    const [size, columns] = [this.size(), this.columns()];
    const drawing = this.drawingOf(row);
    this.tip.set({
      x: drawing.left + (at % columns) * size,
      y: drawing.top + Math.floor(at / columns) * size,
      size,
    });
    this.pointed.set({ row, at, byKeyboard });
  }

  private cellAt(event: MouseEvent, row: number): number | null {
    const drawing = this.drawingOf(row);
    const column = Math.floor((event.clientX - drawing.left) / this.size());
    const line = Math.floor((event.clientY - drawing.top) / this.size());
    if (column < 0 || column >= this.columns() || line < 0) return null;
    const at = line * this.columns() + column;
    return at < this.rows()[row].cells.length ? at : null;
  }

  private drawingOf(row: number): DOMRect {
    const list = this.lists()[row].nativeElement;
    return (list.querySelector('svg') as Element).getBoundingClientRect();
  }

  /** The room for the marks in a row. */
  private measure(): void {
    const list = this.lists()[0]?.nativeElement;
    if (!list?.clientWidth) return;
    const style = getComputedStyle(list);
    const padding = parseFloat(style.paddingLeft) + parseFloat(style.paddingRight);
    this.width.set(list.clientWidth - padding);
  }

  private finished(): FinishedCrawl | null {
    const crawl = this.crawl();
    return 'data' in crawl ? (crawl as FinishedCrawl) : null;
  }

  private groupWords(group: Group): { label: string; say?: (n: number) => string } {
    const groups = this.t().lenses[this.lens()].groups;
    return (groups as Partial<Record<Group, { label: string }>>)[group] ?? { label: '' };
  }

  private names(key: BandKey): { short: string; unit: string; name: string } {
    const t = this.t();
    if (typeof key !== 'number') return t[key];
    const name = key === 0 ? t.startPage : t.clicksFromStart(key);
    return { short: String(key), unit: t.clicksUnit(key), name };
  }

  private noteOf(
    cells: readonly number[],
    pages: readonly Page[],
    lit: ReadonlySet<number> | null,
  ): string {
    if (lit) return this.t().shown(cells.filter((i) => lit.has(i)).length);
    const said = LENSES[this.lens()].flatMap(({ key, has }) => {
      const n = cells.reduce((sum, i) => sum + Number(has(pages[i])), 0);
      return (n && this.groupWords(key).say?.(n)) || [];
    });
    return said.join(', ') || this.t().lenses[this.lens()].quiet;
  }
}
