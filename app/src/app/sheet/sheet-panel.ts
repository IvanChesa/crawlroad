import {
  Component,
  ElementRef,
  afterRenderEffect,
  computed,
  inject,
  untracked,
  viewChild,
} from '@angular/core';
import { Notices } from '../core/notices';
import { OpenCrawl } from '../core/open-crawl';
import { Sheet } from '../core/sheet';
import { markOf } from '../model/crawl';
import { Sign } from '../text/sign';
import { UrlText } from '../text/text';
import { UrlWords } from '../words/url-words';
import { Words } from '../words/words';
import { SheetBody } from './sheet-body';

/**
 * Everything that is known of a URL. On a wide screen it stays beside the desk, so that one can go
 * through a list with it open. On the rest it covers the desk, and everything else waits.
 */
@Component({
  selector: 'app-sheet-panel',
  imports: [SheetBody, Sign, UrlText],
  templateUrl: './sheet-panel.html',
  host: { '(document:keydown.escape)': 'escape()' },
})
export class SheetPanel {
  protected readonly sheet = inject(Sheet);
  protected readonly crawl = inject(OpenCrawl).any;
  protected readonly urlWords = inject(UrlWords);
  private readonly notices = inject(Notices);
  protected readonly t = inject(Words).t;

  protected readonly page = computed(() => {
    const at = this.sheet.page();
    return at === null ? undefined : this.crawl()?.pages[at];
  });
  protected readonly mark = computed(() => {
    const page = this.page();
    return page ? markOf(page, 'response') : 'ok';
  });
  /** A link to the site, that can only be of the web. */
  protected readonly link = computed(() => {
    const url = this.page()?.u ?? '';
    return /^https?:\/\//i.test(url) ? url : null;
  });
  protected readonly position = computed(() => {
    const now = this.sheet.now();
    if (!now || now.list.length < 2) return '';
    const { inTable, inRow, withFinding, position } = this.t().sheet;
    const where = { table: inTable, problem: withFinding, row: inRow, '': '' }[now.name];
    return position(now.at + 1, now.list.length, where);
  });
  protected readonly isAtEnd = computed(() => {
    const now = this.sheet.now();
    return !now || now.at >= now.list.length - 1;
  });
  protected readonly backTo = computed(() => {
    const back = this.sheet.now()?.back;
    const page = back && this.crawl()?.pages[back.list[back.at]];
    return page ? this.t().sheet.backTo(page.path) : '';
  });

  private readonly dialog = viewChild.required<ElementRef<HTMLDialogElement>>('dialog');
  // Its text is a component, and without `read` that is what the name gives.
  private readonly heading = viewChild('heading', { read: ElementRef<HTMLElement> });
  private readonly body = viewChild<ElementRef<HTMLElement>>('body');
  private readonly beside = matchMedia('(min-width: 75rem)');

  constructor() {
    this.beside.addEventListener('change', () => {
      // It changes from one way to the other without closing for anybody.
      if (this.dialog().nativeElement.open) this.show();
    });
    let shown: number | undefined;
    afterRenderEffect(() => {
      const page = this.page()?.i;
      const dialog = this.dialog().nativeElement;
      const heading = this.heading()?.nativeElement;
      const body = this.body()?.nativeElement;
      if (page === shown) return;
      const wasOpen = shown !== undefined;
      shown = page;
      untracked(() => {
        if (page === undefined) {
          dialog.close();
          this.giveBack();
          return;
        }
        if (!wasOpen) this.show();
        body?.scrollTo(0, 0);
        // The buttons to go through a list keep the keyboard.
        if (!document.activeElement?.closest('.sheet-foot'))
          heading?.focus({ preventScroll: true });
        else this.notices.say(this.page()?.path ?? '');
      });
    });
  }

  protected step(by: number, other: 'previous' | 'next'): void {
    const now = this.sheet.now();
    // At the end of the list that button goes off, and the keyboard goes to the other one.
    if (now && now.list[now.at + 2 * by] === undefined)
      setTimeout(() => document.getElementById(`sheet-${other}`)?.focus());
    this.sheet.step(by);
  }

  protected copy(url: string): void {
    void this.notices.copy(url, this.t().copied(1));
  }

  /** Beside the desk it is not modal, and the browser does not close it with the Escape key. */
  protected escape(): void {
    if (!document.querySelector('dialog:modal')) this.sheet.close();
  }

  private show(): void {
    const dialog = this.dialog().nativeElement;
    dialog.close();
    if (this.beside.matches) dialog.show();
    else dialog.showModal();
  }

  private giveBack(): void {
    const { opener } = this.sheet;
    if (opener?.isConnected && opener !== document.body) opener.focus({ preventScroll: true });
    this.sheet.opener = null;
  }
}
