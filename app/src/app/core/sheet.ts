import { Location } from '@angular/common';
import { Injectable, computed, inject, signal } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { ActivatedRoute, Router } from '@angular/router';

/** The list from which a URL was opened: the previous and the next one are of it. */
export type ListName = 'table' | 'problem' | 'row' | '';

interface Trail {
  list: readonly number[];
  at: number;
  name: ListName;
  /** Where somebody was before following a link of the sheet. */
  back: Trail | null;
}

/**
 * Which URL has its sheet open. It goes in the address, `?url=12`, so that the back button closes it
 * and reloading brings it back; the list that it was opened from does not.
 */
@Injectable({ providedIn: 'root' })
export class Sheet {
  private readonly location = inject(Location);
  private readonly router = inject(Router);
  private readonly params = toSignal(inject(ActivatedRoute).queryParamMap);
  private readonly trail = signal<Trail | null>(null);

  /** The position of the URL in the crawl. */
  readonly page = computed(() => {
    const text = this.params()?.get('url');
    return text && /^\d{1,7}$/.test(text) ? Number(text) : null;
  });
  readonly now = computed<Trail | null>(() => {
    const page = this.page();
    if (page === null) return null;
    const trail = this.trail();
    if (trail && trail.list[trail.at] === page) return trail;
    return { list: [page], at: 0, name: '', back: null };
  });

  /** What had the keyboard when it was opened, to give it back. */
  opener: HTMLElement | null = null;

  open(page: number, list: readonly number[] = [page], name: ListName = ''): void {
    if (this.page() === null) this.opener = document.activeElement as HTMLElement | null;
    const at = list.indexOf(page);
    this.trail.set(
      at < 0 ? { list: [page], at: 0, name: '', back: null } : { list, at, name, back: null },
    );
    this.show(page);
  }

  /** A link inside of the sheet: it can go back to where it was. */
  follow(page: number): void {
    this.trail.set({ list: [page], at: 0, name: '', back: this.now() });
    this.show(page);
  }

  back(): void {
    const back = this.now()?.back;
    if (!back) return;
    this.trail.set(back);
    this.show(back.list[back.at]);
  }

  step(by: number): void {
    const now = this.now();
    const page = now?.list[now.at + by];
    if (!now || page === undefined) return;
    this.trail.set({ ...now, at: now.at + by });
    this.show(page);
  }

  /** The same as the back button, unless the sheet was in the address from the start. */
  close(): void {
    if (this.page() === null) return;
    if (this.isStep()) this.location.back();
    else this.show(null);
  }

  /** Opening it is a step that the back button undoes. Going through a list with it open is not. */
  private show(page: number | null): void {
    const isOpening = page !== null && this.page() === null;
    void this.router.navigate([], {
      queryParams: { url: page },
      queryParamsHandling: 'merge',
      replaceUrl: !isOpening,
      state: { isSheetStep: isOpening || (page !== null && this.isStep()) },
    });
  }

  private isStep(): boolean {
    return !!(this.location.getState() as { isSheetStep?: boolean } | null)?.isSheetStep;
  }
}
