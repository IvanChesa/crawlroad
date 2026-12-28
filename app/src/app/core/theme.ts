import { Injectable, effect, signal } from '@angular/core';
import { store } from './store';

export type ThemeName = '' | 'light' | 'dark';

/** Light or dark. Without choosing, the one of the computer. */
@Injectable({ providedIn: 'root' })
export class Theme {
  readonly name = signal<ThemeName>(first());

  constructor() {
    effect(() => {
      const name = this.name();
      if (name) document.documentElement.dataset['theme'] = name;
      else delete document.documentElement.dataset['theme'];
    });
  }

  use(name: ThemeName): void {
    this.name.set(name);
    store.set('theme', name);
  }
}

function first(): ThemeName {
  const kept = store.get('theme');
  return kept === 'light' || kept === 'dark' ? kept : '';
}
