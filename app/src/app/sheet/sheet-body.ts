import { NgTemplateOutlet } from '@angular/common';
import { Component, computed, inject, input } from '@angular/core';
import { Router } from '@angular/router';
import { Canonical, UrlRef } from '../core/api-types';
import { Comparisons } from '../core/comparisons';
import { OpenCrawl } from '../core/open-crawl';
import { Place } from '../core/place';
import {
  Crawl,
  FinishedCrawl,
  Page,
  Rule,
  SIGN_OF,
  isNotForSearch,
  isOnlyLoaded,
  isPage,
  isUnreadable,
  shortUrl,
} from '../model/crawl';
import { Pairs } from '../changes/pairs';
import { Detail } from '../text/detail';
import { PageButton } from '../text/page-button';
import { Sign } from '../text/sign';
import { RichText, SaidText, UrlText } from '../text/text';
import { UrlWords } from '../words/url-words';
import { Words } from '../words/words';
import { hopsOf, redirectingTo, wayTo } from './trails';

const REDIRECTING_MAX = 12;

/** The inside of the sheet: what is known of a URL, in parts. The same as in the report. */
@Component({
  selector: 'app-sheet-body',
  imports: [Detail, NgTemplateOutlet, PageButton, Pairs, RichText, SaidText, Sign, UrlText],
  templateUrl: './sheet-body.html',
})
export class SheetBody {
  readonly page = input.required<Page>();

  private readonly comparisons = inject(Comparisons);
  private readonly open = inject(OpenCrawl);
  private readonly place = inject(Place).now;
  private readonly router = inject(Router);
  protected readonly urlWords = inject(UrlWords);
  protected readonly words = inject(Words);
  protected readonly t = this.words.t;
  protected readonly w = this.words.w;
  /** The words of the sheet. */
  protected readonly s = computed(() => this.t().sheet);

  protected readonly crawl = computed(() => this.open.any() as Crawl);
  protected readonly finished = this.open.finished;
  protected readonly named = computed(() => this.crawl().named);
  /** What was read of its HTML, if it could be read. */
  protected readonly html = computed(() => (isUnreadable(this.page()) ? undefined : this.page().h));

  protected readonly problems = computed(() => {
    const rules = (this.finished() as FinishedCrawl | null)?.rules ?? [];
    return this.page().issues.map((row) => {
      const rule = rules[row[0]];
      return {
        row,
        rule,
        sign: SIGN_OF[rule.severity],
        hasDetail: row[2].length > 0,
        hasMore: rule.rows.length > 1 && this.place().box !== `problem/${rule.code}`,
      };
    });
  });

  /** How it was in the crawl before, if something changed. */
  protected readonly changed = computed(() => {
    const url = this.comparisons.before()?.byUrl.get(this.page().u);
    return url?.k && url.was && url.now ? url : null;
  });

  protected readonly isAnswerCompressible = computed(() => {
    const p = this.page();
    return (!!p.z || isPage(p) || !!p.lo) && p.cls === 'ok';
  });
  protected readonly hops = computed(() => hopsOf(this.crawl(), this.page()));

  protected readonly indexable = computed(() => {
    const p = this.page();
    if (isNotForSearch(p)) return this.s().notAPage;
    return p.ix ? this.t().yes : this.s().notBecause(this.urlWords.whyNot(p));
  });
  protected readonly canonicals = computed(() => {
    const [p, h, s] = [this.page(), this.html(), this.s()];
    const all: { to: Canonical; note: string }[] = [];
    if (h?.c != null) all.push({ to: h.c, note: h.cn ? s.canonicalTags(h.cn) : '' });
    for (const to of p.ch ?? []) if (to !== h?.c) all.push({ to, note: s.canonicalHeader });
    return all.map(({ to, note }) => ({
      note,
      isThis: to === 1,
      ref: to === 1 ? '' : this.known(to),
    }));
  });

  protected readonly versions = computed(() =>
    (this.page().hl ?? []).map(([code, to, places]) => {
      const known = typeof to === 'number' ? this.crawl().pages[to] : undefined;
      const isThis = known === this.page();
      const answer = known ? (isThis ? '' : this.urlWords.status(known)) : this.s().notInCrawl;
      const note = [answer, this.s().namedIn(places)].filter(Boolean).join('; ');
      return { code, to, isThis, note };
    }),
  );

  protected readonly structured = computed(() => {
    const h = this.html();
    return h?.ld ? this.s().jsonLd(h.ld, h.lx ?? 0, h.lu ?? 0) : this.t().none;
  });

  protected readonly extracted = computed(() => {
    const fields = this.finished()?.data.settings.extract ?? [];
    return (this.page().xt ?? []).map((found, k) => ({
      name: fields[k]?.name ?? '',
      values: found?.[0] ?? [],
      text: !found ? this.s().tookTooLong : found[1] ? '' : this.t().none,
      more: found && found[1] > found[0].length ? this.s().valuesOf(found[0].length, found[1]) : '',
    }));
  });

  /** Without a page that links to it, what is known of its links is nothing. */
  protected readonly hasLinks = computed(() => !!this.finished() && !isOnlyLoaded(this.page()));
  protected readonly redirecting = computed(() => redirectingTo(this.crawl(), this.page()));
  protected readonly firstRedirecting = computed(() =>
    this.redirecting().slice(0, REDIRECTING_MAX),
  );
  protected readonly linkedFrom = computed(() => {
    const [n, s] = [this.page().n ?? 0, this.s()];
    if (this.named()) return s.pagesHere(n);
    return this.redirecting().length ? s.onlyRedirected : s.pages(n);
  });
  protected readonly way = computed(() => wayTo(this.crawl(), this.page()));
  protected readonly links = computed(() =>
    (this.page().in ?? []).map(([from, text, image, nofollow]) => {
      const [before, after] = around(this.s().withTextHtml);
      return {
        from,
        text: image ? '' : text,
        before: image ? this.s().asImage : text ? before : this.s().withNoText,
        after: (text && !image ? after : '') + (nofollow ? `, ${this.s().nofollow}` : ''),
      };
    }),
  );

  /** The refresh of a page names the URL where it goes in the middle of a sentence. */
  protected readonly refresh = computed(() => {
    const rf = this.html()?.rf;
    if (!rf) return null;
    const [seconds, to] = rf;
    if (to === this.page().i) return { before: this.s().reloads(seconds), to: null, after: '' };
    const [before, after] = around((url) => this.s().refreshHtml(seconds, url));
    return { before, to, after };
  });

  protected isKnown(ref: UrlRef): ref is number {
    return typeof ref === 'number' && !!this.crawl().pages[ref];
  }

  protected short(ref: UrlRef): string {
    return shortUrl(this.crawl().origin, String(ref));
  }

  protected characters(text: string, length: number | undefined): string {
    return this.s().characters(length ?? [...text].length);
  }

  protected openRule(rule: Rule): void {
    void this.router.navigate(['/crawl', this.finished()?.id, 'problem', rule.code]);
  }

  /** The position of a URL, or itself if it is not in the crawl. */
  private known(url: string): UrlRef {
    const page = this.crawl().pages.find((p) => p.u === url);
    return page ? page.i : url;
  }
}

/** A sentence with something in the middle that is not text: what goes before, and what goes after. */
function around(sentence: (middle: string) => string): [before: string, after: string] {
  const [before, after = ''] = sentence('\u0000').split('\u0000');
  return [before, after];
}
