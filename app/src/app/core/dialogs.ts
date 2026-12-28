import { Injectable, signal } from '@angular/core';
import { KeptCrawl } from './api-types';

/** The questions that can be open. There is one at a time. */
export type Question =
  | { kind: 'settings' }
  | { kind: 'stop' }
  /** `why` it could not go to the Recycle Bin: then, it is asked whether to delete it for ever. */
  | { kind: 'delete'; crawl: KeptCrawl; why?: string }
  | { kind: 'note'; crawl: KeptCrawl }
  | { kind: 'quit' };

@Injectable({ providedIn: 'root' })
export class Dialogs {
  readonly question = signal<Question | null>(null);

  ask(question: Question): void {
    this.question.set(question);
  }

  close(): void {
    this.question.set(null);
  }
}
