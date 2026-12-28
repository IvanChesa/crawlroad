import { Component, computed, inject, output } from '@angular/core';
import { Api } from '../core/api';
import { Lang } from '../core/api-types';
import { Crawls } from '../core/crawls';
import { Dialogs } from '../core/dialogs';
import { Live } from '../core/live';
import { Notices } from '../core/notices';
import { Theme, ThemeName } from '../core/theme';
import { RichText } from '../text/text';
import { Words } from '../words/words';
import { Ask } from './ask';

@Component({
  selector: 'app-settings-dialog',
  imports: [Ask, RichText],
  templateUrl: './settings-dialog.html',
})
export class SettingsDialog {
  readonly closed = output();
  protected readonly words = inject(Words);
  protected readonly theme = inject(Theme);
  protected readonly w = this.words.w;
  protected readonly api = inject(Api);
  private readonly crawls = inject(Crawls);
  private readonly dialogs = inject(Dialogs);
  private readonly live = inject(Live);
  private readonly notices = inject(Notices);

  /** "4 crawls, 2.1 MB. Nothing in this folder…" */
  protected readonly kept = computed(() => {
    const listing = this.crawls.listing();
    const size = this.words.t().bytes(listing?.bytes ?? 0);
    return this.w().settings.folderText(listing?.crawls.length ?? 0, size);
  });

  protected readonly languages: { value: Lang; label: string }[] = [
    { value: 'en', label: 'English' },
    { value: 'es', label: 'Español' },
  ];
  protected readonly themes: { value: ThemeName; label: 'likeComputer' | 'light' | 'dark' }[] = [
    { value: '', label: 'likeComputer' },
    { value: 'light', label: 'light' },
    { value: 'dark', label: 'dark' },
  ];

  protected async openFolder(): Promise<void> {
    try {
      await this.api.post('/api/open-folder');
    } catch (error) {
      this.notices.failed(error);
    }
  }

  protected async quit(): Promise<void> {
    if (this.live.isRunning()) return this.dialogs.ask({ kind: 'quit' });
    this.closed.emit();
    try {
      await this.live.quit();
    } catch (error) {
      this.notices.failed(error);
    }
  }
}
