import { Component, computed, inject, input, linkedSignal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Api } from '../core/api';
import { Heading } from '../core/focus';
import { OpenCrawl } from '../core/open-crawl';
import { Start } from '../core/start';
import { DepthMap } from '../map/depth-map';
import { FinishedCrawl, Lens, Mark } from '../model/crawl';
import { Sign } from '../text/sign';
import { Words } from '../words/words';
import { BackBar } from './back-bar';
import { HowMade } from './how-made';

/** The first box: what the crawl found, in a sentence, and its map. */
@Component({
  selector: 'app-map-desk',
  imports: [BackBar, DepthMap, Heading, HowMade, RouterLink, Sign],
  templateUrl: './map-desk.html',
})
export class MapDesk {
  /** From the address: leave lit only the URLs with this problem. */
  readonly problem = input<string>();

  private readonly api = inject(Api);
  private readonly open = inject(OpenCrawl);
  protected readonly start = inject(Start);
  private readonly words = inject(Words);
  protected readonly t = this.words.t;
  protected readonly w = this.words.w;

  protected readonly crawl = computed(() => this.open.finished() as FinishedCrawl);
  protected readonly kept = this.open.kept;
  protected readonly lens = linkedSignal<Lens>(() => (this.problem() ? 'issues' : 'response'));

  /** It counts URLs, and the strip counts problems: each one says which. */
  protected readonly verdict = computed<{ mark: Mark; text: string }>(() => {
    const t = this.t();
    const inside = this.crawl().pages.filter((p) => !p.x);
    const errors = inside.filter((p) => p.err).length;
    const warnings = inside.filter((p) => p.warn).length;
    if (!inside.length) return { mark: 'blocked', text: t.verdictEmpty };
    if (errors) return { mark: 'broken', text: t.verdictErrors(errors, inside.length) };
    if (warnings) return { mark: 'warn', text: t.verdictWarnings(warnings, inside.length) };
    return { mark: 'ok', text: t.verdictClean(inside.length) };
  });

  protected readonly lede = computed(() => {
    const {
      tool,
      seed,
      summary: s,
      duration,
      settings,
      truncated,
      interrupted,
    } = this.crawl().data;
    const broken = s.client_errors + s.server_errors + s.failed_requests;
    const files = s.internal_urls - s.html_pages - s.redirects - broken - s.blocked_by_robots;
    const t = this.t();
    const mode = settings.mode === 'site' ? undefined : settings.mode;
    const lede = t.lede(tool, seed, s, broken, files, t.duration(duration), mode);
    if (!truncated && !interrupted) return lede;
    // The report says that it was cut right after. Here the whole sentence has to be true.
    return lede
      .replace('followed every link', 'followed the links')
      .replace('siguió todos los enlaces', 'siguió los enlaces');
  });

  protected readonly next = computed(() =>
    this.crawl().found.find((rule) => !this.open.lookedAt().has(rule.code)),
  );
  protected readonly hasStarted = computed(() => this.open.lookedAt().size > 0);

  /** The same crawl with room for ten times more, to change it before it starts. */
  protected async crawlHigher(): Promise<void> {
    const kept = this.kept();
    if (!kept) return;
    const most = (this.crawl().data.settings.max_pages || 1) * 10;
    const { options, missing, headers } = kept.again;
    await this.start.write({ request: { ...options, max_urls: most }, missing, headers });
  }

  protected readonly checks = computed(() => this.api.about()?.checks ?? this.crawl().rules.length);
}
