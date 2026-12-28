import { Injectable, computed, effect, signal } from '@angular/core';
import { Both, Lang } from '../core/api-types';
import { store } from '../core/store';
import { en } from './en';
import { es } from './es';
import { ChangeWords, ReportWords, changeWords, reportWords } from './report-words';

export type AppWords = typeof en;

const WORDS: Record<Lang, AppWords> = { en, es };

/** Everything that the application says. A text that is missing in one language does not compile. */
@Injectable({ providedIn: 'root' })
export class Words {
  readonly lang = signal<Lang>(firstLang());
  /** The words of the application. */
  readonly w = computed<AppWords>(() => WORDS[this.lang()]);
  /** The ones that it shares with the reports. */
  readonly t = computed<ReportWords>(() => reportWords(this.lang()));

  /** The ones that it shares with the report of what changed. */
  readonly c = computed<ChangeWords>(() => changeWords(this.lang()));

  constructor() {
    effect(() => {
      document.documentElement.lang = this.lang();
    });
  }

  use(lang: Lang): void {
    this.lang.set(lang);
    store.set('lang', lang);
  }

  /** What comes from the program in the two languages. */
  of(both: Both): string {
    return both[this.lang()];
  }
}

function firstLang(): Lang {
  const kept = store.get('lang');
  if (kept === 'en' || kept === 'es') return kept;
  return navigator.language.toLowerCase().startsWith('es') ? 'es' : 'en';
}
