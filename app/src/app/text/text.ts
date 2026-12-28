// Text with something inside. Whatever comes from a crawled site goes through here or through an
// interpolation, always as text: there is no HTML made by hand in this application.
import { Component, computed, inject, input } from '@angular/core';
import { Page } from '../model/crawl';
import { Words } from '../words/words';

/** Cuts a URL after its separators, so that a line can break there and not in the middle of a word. */
export const urlPieces = (url: string): string[] => url.split(/(?<=.[/?=&])(?!\/)/s);

@Component({
  selector: '[appUrl]',
  // In one line: a space here would be a space inside of the URL.
  template: '@for (piece of pieces(); track $index) {@if (!$first) {<wbr>}{{ piece }}}',
})
export class UrlText {
  readonly appUrl = input.required<string>();
  protected readonly pieces = computed(() => urlPieces(this.appUrl()));
}

export interface RichPiece {
  text: string;
  isCode: boolean;
}

/** Texts of ours with `code` between backticks, or with the name of a <tag>. */
export function richPieces(text: string): RichPiece[] {
  return text
    .split(/(`[^`]+`|<\/?[a-z][a-z0-9]*>)/)
    .map((piece, i) => ({ text: piece.replace(/^`|`$/g, ''), isCode: i % 2 === 1 }))
    .filter((piece) => piece.text);
}

@Component({
  selector: '[appRich]',
  // In one line, for the same reason.
  template:
    '@for (piece of pieces(); track $index) {@if (piece.isCode) {<code>{{ piece.text }}</code>} @else {{{ piece.text }}}}',
})
export class RichText {
  readonly appRich = input.required<string>();
  protected readonly pieces = computed(() => richPieces(this.appRich()));
}

const TAG = /^[a-z]{2,3}(-[a-z0-9]{2,8})*$/i;

/** Words of the crawled site, in the language that its page declares. */
@Component({
  selector: 'bdi[appSaid]',
  template: '{{ appSaid() }}',
  host: { '[attr.lang]': 'lang()' },
})
export class SaidText {
  readonly appSaid = input.required<string>();
  readonly by = input<Page>();
  private readonly words = inject(Words);

  protected readonly lang = computed(() => {
    const tag = this.by()?.h?.lang;
    if (!tag || !TAG.test(tag)) return null;
    return tag.split('-')[0].toLowerCase() === this.words.lang() ? null : tag;
  });
}
