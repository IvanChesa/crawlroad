import { Component, inject, output } from '@angular/core';
import { Lang } from '../core/api-types';
import { Theme, ThemeName } from '../core/theme';
import { Words } from '../words/words';
import { Ask } from './ask';

@Component({
  selector: 'app-settings-dialog',
  imports: [Ask],
  templateUrl: './settings-dialog.html',
})
export class SettingsDialog {
  readonly closed = output();
  protected readonly words = inject(Words);
  protected readonly theme = inject(Theme);
  protected readonly w = this.words.w;

  protected readonly languages: { value: Lang; label: string }[] = [
    { value: 'en', label: 'English' },
    { value: 'es', label: 'Español' },
  ];
  protected readonly themes: { value: ThemeName; label: 'likeComputer' | 'light' | 'dark' }[] = [
    { value: '', label: 'likeComputer' },
    { value: 'light', label: 'light' },
    { value: 'dark', label: 'dark' },
  ];
}
