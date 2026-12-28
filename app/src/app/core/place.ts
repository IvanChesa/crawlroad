import { Injectable, computed, inject } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { NavigationEnd, Router } from '@angular/router';
import { filter, map, startWith } from 'rxjs';

export interface PlaceName {
  screen: 'home' | 'crawl' | 'live';
  /** The crawl that is open. */
  id: string;
  /** The open box of the strip, as in its address: `map`, `problem/broken-page`. */
  box: string;
  /** On a phone there is one thing on screen: the strip, or the open box. */
  side: 'strip' | 'desk';
}

/** Where an address leads: `/crawl/7c0f…/problem/broken-page`, `/now/map`. */
export function placeOf(url: string): PlaceName {
  const [first, ...rest] = url.split(/[?#]/)[0].split('/').filter(Boolean);
  const isCrawl = first === 'crawl';
  if (!isCrawl && first !== 'now') return { screen: 'home', id: '', box: '', side: 'desk' };
  const id = isCrawl ? decodeURIComponent(rest.shift() ?? '') : '';
  return {
    screen: isCrawl ? 'crawl' : 'live',
    id,
    box: rest.join('/') || 'map',
    side: rest.length ? 'desk' : 'strip',
  };
}

@Injectable({ providedIn: 'root' })
export class Place {
  private readonly router = inject(Router);

  private readonly url = toSignal(
    this.router.events.pipe(
      filter((event) => event instanceof NavigationEnd),
      map((event) => event.urlAfterRedirects),
      startWith(this.router.url),
    ),
    { requireSync: true },
  );

  readonly now = computed(() => placeOf(this.url()), {
    equal: (a, b) => a.screen === b.screen && a.id === b.id && a.box === b.box && a.side === b.side,
  });
}
