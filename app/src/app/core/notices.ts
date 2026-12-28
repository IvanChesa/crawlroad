import { Injectable, inject, signal } from '@angular/core';
import { Words } from '../words/words';
import { ApiError, NoProgram } from './api';

const TOAST_MS = 6000;

/** What is told to people: a short confirmation that goes away, and what a screen reader has to hear. */
@Injectable({ providedIn: 'root' })
export class Notices {
  private readonly words = inject(Words);

  readonly toastText = signal('');
  readonly spoken = signal('');
  private timer: ReturnType<typeof setTimeout> | undefined;

  say(text: string): void {
    // The same text twice has to be heard twice.
    this.spoken.set('');
    requestAnimationFrame(() => this.spoken.set(text));
  }

  toast(text: string): void {
    this.toastText.set(text);
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.toastText.set(''), TOAST_MS);
    this.say(text);
  }

  /** Why something could not be done, in the words of the program. */
  failed(error: unknown): void {
    this.toast(this.reason(error));
  }

  reason(error: unknown): string {
    if (error instanceof ApiError) {
      const { message, detail } = error.refusal;
      const text = this.words.of(message);
      return detail ? `${text.replace(/\.$/, '')} (${detail}).` : text;
    }
    if (error instanceof NoProgram) return this.words.w().top.closedFirst;
    console.error(error);
    return this.words.w().somethingWrong;
  }

  async copy(text: string, done: string): Promise<void> {
    try {
      await navigator.clipboard.writeText(text);
      this.toast(done);
    } catch {
      this.toast(this.words.t().cannotCopy);
    }
  }
}
