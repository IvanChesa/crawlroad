import { Injectable, inject } from '@angular/core';
import { Crawl, Page, SEVERITIES, isPage, pathOf } from '../model/crawl';
import { Words } from './words';

/** What is said of a URL: its answer, what it is, why it cannot be indexed. */
@Injectable({ providedIn: 'root' })
export class UrlWords {
  private readonly t = inject(Words).t;

  /** "404 Not Found", "Blocked by robots.txt" */
  status(p: Page): string {
    const t = this.t();
    if (p.s) {
      const reason = (t.reasons as Record<number, string>)[p.s];
      return reason ? `${p.s} ${reason}` : String(p.s);
    }
    return p.rb ? t.blocked : p.e ? t.noAnswer : t.notRequested;
  }

  /** "404", "blocked" */
  shortStatus(p: Page): string {
    const t = this.t();
    if (p.s) return String(p.s);
    return p.rb ? t.blockedShort : p.e ? t.noAnswerShort : t.notRequestedShort;
  }

  kind(p: Page): string {
    return this.t().kinds[kindOf(p)];
  }

  /** Whether there is something to say apart from that it is a URL. */
  hasKind(p: Page): boolean {
    return kindOf(p) !== 'url';
  }

  /** What is said of a URL where a page would show its title. */
  about(crawl: Crawl, p: Page): string {
    const t = this.t();
    if (p.r != null) return t.redirectsTo(pathOf(crawl, p.r));
    if (p.e) return p.e;
    if (p.rb) return t.blocked;
    if (p.s && p.s >= 400) return (t.reasons as Record<number, string>)[p.s] ?? t.errorAnswer;
    return p.x || !p.ct ? this.kind(p) : t.kindAndType(this.kind(p), p.ct);
  }

  whyNot(p: Page): string {
    return (this.t().why as Record<string, string>)[p.why ?? ''] ?? p.why ?? '';
  }

  /** "2 errors, 1 notice" */
  problems(p: Page): string {
    const n = { error: p.err, warning: p.warn, notice: p.note };
    return SEVERITIES.filter((s) => n[s])
      .map((s) => this.t().severity[s].count(n[s]))
      .join(', ');
  }
}

function kindOf(p: Page) {
  if (p.lo && p.cls !== 'redirect') return p.lo.kind;
  if (p.x) return 'external';
  if (isPage(p)) return 'page';
  if (p.cls === 'redirect') return 'redirect';
  if (p.cls !== 'ok' || !p.ct) return 'url';
  if (p.ct.startsWith('image/')) return 'image';
  if (p.ct === 'application/pdf') return 'pdf';
  return p.ct.startsWith('text/html') ? 'page' : 'file';
}
