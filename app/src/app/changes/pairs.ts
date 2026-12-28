import { NgTemplateOutlet } from '@angular/common';
import { Component, computed, inject, input } from '@angular/core';
import { ChangedState, ChangedUrl } from '../core/api-types';
import { shortUrl } from '../model/crawl';
import { UrlText } from '../text/text';
import { Words } from '../words/words';
import { DiffText } from './diff-text';
import { State } from './state';
import { DiffPiece, wordsApart } from './word-diff';

interface TextPair {
  name: string;
  before: DiffPiece[];
  now: DiffPiece[];
}

const TEXTS = [
  ['title', 't'],
  ['description', 'ds'],
  ['heading', 'h1'],
] as const;

/** What changed of a URL: how it was, and how it is. */
@Component({
  selector: 'dl[appPairs]',
  imports: [DiffText, NgTemplateOutlet, State, UrlText],
  templateUrl: './pairs.html',
  host: { class: 'pairs' },
})
export class Pairs {
  readonly appPairs = input.required<ChangedUrl>();
  readonly origin = input.required<string>();
  protected readonly c = inject(Words).c;

  private readonly fields = computed(() => this.appPairs().ch ?? []);
  protected readonly hasState = computed(() => {
    const { was, now } = this.appPairs();
    const fields = this.fields();
    return (
      !was ||
      !now ||
      !fields.length ||
      fields.some((f) => ['status', 'redirect', 'index'].includes(f))
    );
  });
  protected readonly hasCanonical = computed(
    // When it is why the page is not indexed, the answer already says it.
    () => this.fields().includes('canonical') && !this.fields().includes('index'),
  );
  protected readonly texts = computed<TextPair[]>(() => {
    const { was, now } = this.appPairs();
    const { what } = this.c();
    return TEXTS.filter(([field]) => this.fields().includes(field)).map(([field, key]) => {
      const [before, after] = wordsApart(was?.[key] ?? '', now?.[key] ?? '');
      return { name: what[field], before, now: after };
    });
  });

  protected canonical(state: ChangedState | undefined): { text?: string; url?: string } {
    const { ownCanonical, noCanonical } = this.c().state;
    if (!state?.c) return { text: noCanonical };
    return state.c === 1 ? { text: ownCanonical } : { url: shortUrl(this.origin(), state.c) };
  }
}
