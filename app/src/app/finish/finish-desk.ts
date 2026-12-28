import { Component, computed, inject, linkedSignal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { FileKind, Lang } from '../core/api-types';
import { Comparisons } from '../core/comparisons';
import { Files } from '../core/files';
import { Heading } from '../core/focus';
import { OpenCrawl } from '../core/open-crawl';
import { BackBar } from '../crawl/back-bar';
import { FinishedCrawl } from '../model/crawl';
import { when } from '../words/dates';
import { Words } from '../words/words';
import { FileRow } from './file-row';
import { sitemapOf } from './sitemap';

/** The end of the road: the report to send, and the data for a spreadsheet or for another program. */
@Component({
  selector: 'app-finish-desk',
  imports: [BackBar, FileRow, Heading, RouterLink],
  templateUrl: './finish-desk.html',
  host: { class: 'holder' },
})
export class FinishDesk {
  private readonly comparisons = inject(Comparisons);
  private readonly open = inject(OpenCrawl);
  protected readonly files = inject(Files);
  protected readonly words = inject(Words);
  protected readonly t = this.words.t;
  protected readonly w = this.words.w;

  protected readonly crawl = computed(() => this.open.finished() as FinishedCrawl);
  protected readonly languages: { value: Lang; label: string }[] = [
    { value: 'en', label: 'English' },
    { value: 'es', label: 'Español' },
  ];
  /** Whoever reads the report may not speak the language of the application. */
  protected readonly lang = linkedSignal(() => this.words.lang());

  /** The problems that nobody has looked at. */
  protected readonly left = computed(() =>
    this.crawl().found.filter((rule) => !this.open.lookedAt().has(rule.code)),
  );
  /** When the crawl before was made, if there is one. */
  protected readonly before = computed(() => {
    const comparison = this.comparisons.before();
    return comparison ? when(comparison.data.was.started, this.words.lang()) : '';
  });
  protected readonly reportText = computed(() => {
    const { errors, warnings, notices } = this.crawl().data.summary;
    const { severity } = this.t();
    return this.w().finish.reportText(
      severity.error.count(errors),
      severity.warning.count(warnings),
      severity.notice.count(notices),
    );
  });
  protected readonly extracted = computed(() =>
    (this.crawl().data.settings.extract ?? []).map((field) => field.name).join(', '),
  );
  protected readonly sitemap = computed(() => {
    const words = this.w().finish;
    const { why, pages } = sitemapOf(this.crawl().data);
    const text = {
      cut: words.sitemapCut,
      named: words.sitemapNamed,
      empty: words.sitemapEmpty,
      large: words.sitemapLarge(pages),
      '': words.sitemapText(pages),
    }[why];
    return { isOff: !!why, text };
  });

  /** Everything that this crawl can give. */
  private readonly all = computed<FileKind[]>(() => [
    'report',
    ...(this.before() ? (['changes', 'changes_table'] as const) : []),
    'issues',
    'pages',
    'links',
    ...(this.extracted() ? (['extracted'] as const) : []),
    ...(this.sitemap().isOff ? [] : (['sitemap'] as const)),
    'crawl',
  ]);

  protected save(file: FileKind): void {
    void this.files.save(file, this.lang());
  }

  protected saveAll(): void {
    void this.files.saveAll(this.all(), this.lang());
  }
}
