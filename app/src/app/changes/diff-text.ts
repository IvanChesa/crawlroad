import { Component, inject, input } from '@angular/core';
import { Words } from '../words/words';
import { DiffPiece } from './word-diff';

/** A text of a page, with the words that are not in the other one. */
@Component({
  selector: 'bdi[appDiff]',
  // In one line: a space here would be a space inside of the text.
  template:
    '@for (piece of appDiff(); track $index) {@if (!piece.isMarked) {{{ piece.text }}} @else if (isBefore()) {<del>{{ piece.text }}</del>} @else {<ins>{{ piece.text }}</ins>}} @empty {<span class="nil">{{ c().state.none }}</span>}',
})
export class DiffText {
  readonly appDiff = input.required<DiffPiece[]>();
  readonly isBefore = input(false);
  protected readonly c = inject(Words).c;
}
