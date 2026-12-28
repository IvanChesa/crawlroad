import { Component, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { Api, ApiError } from '../core/api';
import { Crawls } from '../core/crawls';
import { Notices } from '../core/notices';
import { Words } from '../words/words';

/** Bring in the `crawl.json` of a crawl made on the command line, and open it. */
@Component({
  selector: 'app-add-crawl',
  template: `
    <button type="button" class="btn" [disabled]="isAdding()" (click)="file.click()">
      {{ isAdding() ? w().sites.adding : w().sites.add }}
    </button>
    <input
      #file
      type="file"
      accept=".json,.gz"
      hidden
      [attr.aria-label]="w().sites.add"
      (change)="add(file.files?.[0]); file.value = ''"
    />
  `,
})
export class AddCrawl {
  private readonly api = inject(Api);
  private readonly crawls = inject(Crawls);
  private readonly notices = inject(Notices);
  private readonly router = inject(Router);
  private readonly words = inject(Words);
  protected readonly w = this.words.w;
  protected readonly isAdding = signal(false);

  protected async add(file: File | undefined): Promise<void> {
    if (!file) return;
    // The program would cut the connection, and the browser could not say why.
    const most = this.api.about()?.limits.crawl_bytes ?? Infinity;
    if (file.size > most) {
      return this.notices.toast(this.w().sites.tooLarge(this.words.t().bytes(most)));
    }
    this.isAdding.set(true);
    try {
      const id = await this.crawls.add(file);
      await this.router.navigate(['/crawl', id]);
      this.notices.toast(this.w().sites.added);
    } catch (error) {
      this.notices.failed(error);
      if (error instanceof ApiError && error.refusal.crawl) {
        await this.router.navigate(['/crawl', error.refusal.crawl]);
      }
    } finally {
      this.isAdding.set(false);
    }
  }
}
