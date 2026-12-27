import { Component, computed, inject, input } from '@angular/core';
import { ChangedState, ChangedUrl } from '../core/api-types';
import { Mark, shortUrl } from '../model/crawl';
import { Sign } from '../text/sign';
import { UrlText } from '../text/text';
import { ChangeWords } from '../words/report-words';
import { Words } from '../words/words';

interface Told {
  mark?: Mark;
  text: string;
  /** Where it leads. */
  url?: string;
}

/** What a URL answered in one of the two crawls. The same as in the change report. */
export function stateOf(state: ChangedState | undefined, unseen: number, c: ChangeWords): Told {
  const s = c.state;
  if (!state) return { text: unseen === 2 ? s.unchecked : unseen ? s.unreached : s.absent };
  if (state.rb) return { mark: 'blocked', text: s.robots };
  if (!state.s) return { mark: 'broken', text: state.e ? `${s.noAnswer}: ${state.e}` : s.noAnswer };
  const reason = (c.reasons as Record<number, string>)[state.s];
  const code = reason ? `${state.s} ${reason}` : String(state.s);
  if (state.s >= 400) return { mark: 'broken', text: code };
  if (state.r) return { mark: 'redirect', text: `${state.s} ${s.to}`, url: state.r };
  if (state.s >= 300) return { mark: 'redirect', text: code };
  if (state.ix) return { mark: 'ok', text: `${code}, ${s.indexable}` };
  switch (state.why) {
    case 'noindex':
      return { mark: 'note', text: `${code}, ${s.noindex}` };
    case 'canonicalised':
      return {
        mark: 'note',
        text: `${code}, ${s.canonicalTo}`,
        url: typeof state.c === 'string' ? state.c : undefined,
      };
    case 'unreadable answer':
      return { mark: 'broken', text: `${code}, ${s.unreadable}` };
    case 'meta refresh':
      return { mark: 'redirect', text: `${code}, ${s.refresh}` };
    default:
      return { mark: 'file', text: code };
  }
}

@Component({
  selector: '[appState]',
  imports: [Sign, UrlText],
  template: `
    @if (told().mark; as mark) {
      <svg [appSign]="mark"></svg>
    }
    <span [class.nil]="!told().mark">{{ told().text }}</span>
    @if (told().url; as url) {
      &ngsp;<span class="u" [appUrl]="short(url)"></span>
    }
  `,
})
export class State {
  readonly appState = input.required<ChangedState | undefined>();
  readonly of = input.required<ChangedUrl>();
  readonly origin = input.required<string>();
  private readonly c = inject(Words).c;
  protected readonly told = computed(() => stateOf(this.appState(), this.of().un ?? 0, this.c()));

  protected short(url: string): string {
    return shortUrl(this.origin(), url);
  }
}
