import { Component, computed, inject, input } from '@angular/core';
import { FinishedCrawl } from '../model/crawl';
import { UrlText } from '../text/text';
import { when } from '../words/dates';
import { Words } from '../words/words';

/** The settings of a crawl, and the command that repeats it. */
@Component({
  selector: 'app-how-made',
  imports: [UrlText],
  templateUrl: './how-made.html',
  host: { class: 'holder' },
})
export class HowMade {
  readonly crawl = input.required<FinishedCrawl>();
  private readonly words = inject(Words);
  protected readonly t = this.words.t;

  protected readonly data = computed(() => this.crawl().data);
  protected readonly facts = computed<[string, string][]>(() => {
    const { data } = this.crawl();
    const { settings: st } = data;
    const t = this.t();
    const a = t.about;
    const end = data.truncated
      ? a.stoppedAtLimit(st.max_pages)
      : data.interrupted
        ? a.wasInterrupted
        : t.yes;
    return [
      [a.started, when(data.started, this.words.lang())],
      [a.took, t.duration(data.duration)],
      [a.ranToTheEnd, end],
      [a.concurrency, t.num(st.concurrency)],
      [a.delay, st.delay_ms ? `${t.num(st.delay_ms)}\u00a0ms` : t.none],
      [a.timeout, a.timeoutValue(st.timeout_secs)],
      [a.maxPages, t.num(st.max_pages)],
      [a.maxDepth, st.max_depth == null ? t.none : a.maxDepthValue(st.max_depth)],
    ];
  });
  protected readonly choices = computed<[string, string][]>(() => {
    const { settings: st } = this.crawl().data;
    const a = this.t().about;
    const list = (texts: string[]) => texts.join(', ') || a.noFilter;
    const facts: [string, string | false | undefined][] = [
      [a.mode, st.mode === 'list' && a.modes.list(st.list_urls ?? 0)],
      [a.mode, st.mode === 'sitemap' && a.modes.sitemap()],
      [a.robots, st.respect_robots ? a.obeyed : a.ignored],
      [a.sitemaps, st.use_sitemaps ? a.read : a.notRead],
      [a.resources, st.check_resources ? a.checked : a.notChecked],
      [a.external, st.check_external ? a.checked : a.notChecked],
      [a.subdomains, st.include_subdomains ? a.crawled : a.notCrawled],
      [a.include, list(st.include)],
      [a.exclude, list(st.exclude)],
      [a.access, st.credentials && a.credentials],
      [a.headers, st.headers?.join(', ')],
      [a.rulesOff, st.disabled_rules?.join(', ')],
    ];
    return facts.filter((fact): fact is [string, string] => !!fact[1]);
  });
}
