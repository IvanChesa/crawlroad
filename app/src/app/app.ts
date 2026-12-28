import { Component, computed, effect, inject, linkedSignal } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { Api } from './core/api';
import { Live } from './core/live';
import { Notices } from './core/notices';
import { Place } from './core/place';
import { Theme } from './core/theme';
import { Questions } from './dialogs/questions';
import { NotConnected } from './shell/not-connected';
import { Top } from './shell/top';
import { Words } from './words/words';

@Component({
  selector: 'app-root',
  imports: [NotConnected, Questions, RouterOutlet, Top],
  templateUrl: './app.html',
  host: { class: 'app' },
})
export class App {
  private readonly api = inject(Api);
  private readonly live = inject(Live);
  protected readonly notices = inject(Notices);
  protected readonly place = inject(Place).now;
  protected readonly w = inject(Words).w;

  protected readonly door = this.api.door;
  /** Once in, what is on the page can still be read when the program goes away. */
  protected readonly wasIn = linkedSignal<boolean, boolean>({
    source: () => this.api.door() === 'in',
    computation: (isIn, before) => isIn || !!before?.value,
  });
  private readonly isClosed = computed(() => this.live.isGone() || this.api.door() === 'out');

  constructor() {
    inject(Theme);
    // The styles look at these: on a phone only one half of a crawl is on screen.
    effect(() => {
      const { screen, side } = this.place();
      document.body.dataset['screen'] = screen === 'home' ? 'home' : 'crawl';
      document.body.dataset['side'] = side;
    });
    effect(() => document.body.classList.toggle('is-closed', this.isClosed()));
  }

  /** The address does not change: with it, the router would go somewhere else. */
  protected skip(event: Event): void {
    event.preventDefault();
    document.getElementById('desk')?.focus();
  }
}
