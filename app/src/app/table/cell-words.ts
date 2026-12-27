import { Injectable, inject } from '@angular/core';
import { Page, isNotForSearch, isPage, isUnreadable } from '../model/crawl';
import { UrlWords } from '../words/url-words';
import { Words } from '../words/words';
import { Column, ColumnKey, linksIn } from './columns';

export interface ColumnWords {
  label: string;
  /** What comes first in each direction. */
  asc: string;
  desc: string;
}

/** What the table says of each URL, on screen and in a CSV. */
@Injectable({ providedIn: 'root' })
export class CellWords {
  private readonly urlWords = inject(UrlWords);
  private readonly words = inject(Words);

  column(key: ColumnKey): ColumnWords {
    const { extra } = this.words.w().table;
    const { columns } = this.words.t();
    return { ...columns, ...extra }[key];
  }

  /** The cells that are only a text. The rest are drawn in the table. */
  text(key: ColumnKey, p: Page): string {
    const t = this.words.t();
    const said = <T>(value: T | null | undefined, how: (value: T) => string) =>
      value == null ? '' : how(value);
    switch (key) {
      case 'index':
        return isNotForSearch(p) ? '' : p.ix ? t.yes : `${t.no}, ${this.urlWords.whyNot(p)}`;
      case 'depth':
        return said(p.d, t.num);
      case 'inl':
        return said(linksIn(p), t.num);
      case 'ms':
        return said(p.ms, t.ms);
      case 'size':
        return said(p.b, t.bytes);
      case 'words':
        return said(p.h?.w, t.num);
      case 'score':
        return said(p.ls, (score) =>
          score.toLocaleString(this.words.lang() === 'es' ? 'es-ES' : 'en-GB', {
            minimumFractionDigits: 2,
            maximumFractionDigits: 2,
          }),
        );
      case 'type':
        return (p.ct ?? '').split(';')[0];
      default:
        return '';
    }
  }

  /** The title of a page, or its description. */
  said(key: ColumnKey, p: Page): string {
    return (key === 'desc' ? p.h?.ds : (p.h?.t ?? p.title)) ?? '';
  }

  /** What is told where there is no title. */
  instead(p: Page, about: string): string {
    return isPage(p) && !isUnreadable(p) ? this.words.t().noTitle : about;
  }

  csvHead(key: ColumnKey): string {
    const { milliseconds, bytes } = this.words.w().table;
    if (key === 'ms') return milliseconds;
    return key === 'size' ? bytes : this.column(key).label;
  }

  /** In a spreadsheet the numbers are numbers, to go on working with them. */
  csvCell({ key, isNumber, value }: Column, p: Page): string | number | null | undefined {
    if (isNumber) return value(p);
    switch (key) {
      case 'url':
        return p.u;
      case 'status':
        return p.s ?? this.urlWords.shortStatus(p);
      case 'issues':
        return this.urlWords.problems(p);
      case 'title':
      case 'desc':
        return this.said(key, p);
      default:
        return this.text(key, p);
    }
  }
}
