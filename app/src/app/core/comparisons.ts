import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { Comparison, comparisonOf } from '../model/comparison';
import { Words } from '../words/words';
import { Api } from './api';
import { ChangesData, Lang } from './api-types';
import { OpenCrawl } from './open-crawl';

const KEPT_IN_MEMORY = 4;

/** What changed between two crawls. */
@Injectable({ providedIn: 'root' })
export class Comparisons {
  private readonly api = inject(Api);
  private readonly open = inject(OpenCrawl);
  private readonly words = inject(Words);
  private readonly memory = new Map<string, Comparison>();

  /** The crawl before the open one, if there is one. */
  readonly previous = computed(() => this.open.kept()?.previous ?? null);
  /** The open crawl since that one, for the strip, the problems and the sheets. `null` until it is read. */
  readonly before = signal<Comparison | null>(null);

  constructor() {
    effect(() => {
      const [id, since, lang] = [this.open.finished()?.id, this.previous(), this.words.lang()];
      untracked(() => this.before.set(null));
      if (!id || !since) return;
      const isWanted = () =>
        id === this.open.finished()?.id && since === this.previous() && lang === this.words.lang();
      untracked(() =>
        this.read(id, since, lang).then(
          (comparison) => isWanted() && this.before.set(comparison),
          // Everything else can be read without it, and its own box says why.
          () => undefined,
        ),
      );
    });
  }

  async read(id: string, since: string, lang: Lang): Promise<Comparison> {
    const name = `${id} ${since} ${lang}`;
    let comparison = this.memory.get(name);
    if (!comparison) {
      const query = new URLSearchParams({ since, lang });
      const path = `/api/crawls/${encodeURIComponent(id)}/changes?${query}`;
      comparison = comparisonOf(since, await this.api.get<ChangesData>(path));
    }
    this.memory.delete(name);
    this.memory.set(name, comparison);
    const [oldest] = this.memory.keys();
    if (this.memory.size > KEPT_IN_MEMORY) this.memory.delete(oldest);
    return comparison;
  }
}
