import {
  Directive,
  ElementRef,
  Injectable,
  OnDestroy,
  afterNextRender,
  inject,
} from '@angular/core';
import { NavigationEnd, Router } from '@angular/router';

/**
 * When somebody goes to another screen the keyboard goes to its heading, as when a page is opened.
 * The heading may take a moment, because the crawl is still being read.
 */
@Injectable({ providedIn: 'root' })
export class Focus {
  private heading: HTMLElement | null = null;
  private isWanted = false;
  private path: string | null = null;

  constructor() {
    inject(Router).events.subscribe((event) => {
      if (!(event instanceof NavigationEnd)) return;
      const path = event.urlAfterRedirects.split(/[?#]/)[0];
      // Opening the sheet of a URL is not going to another screen, and the first page has the focus
      // that the browser gives it.
      const isAnother = this.path !== null && this.path !== path;
      this.path = path;
      if (isAnother) this.want();
    });
  }

  /** Take the keyboard to the heading, now or when it is there. */
  want(): void {
    this.isWanted = true;
    // The screen of before is still there at this moment.
    setTimeout(() => this.heading && this.arrived(this.heading));
  }

  /** The next screen takes the place of this one: nobody is moved from where they were. */
  skipNext(): void {
    this.path = null;
  }

  arrived(heading: HTMLElement): void {
    this.heading = heading;
    if (!this.isWanted || !heading.isConnected) return;
    // On a phone the desk can be hidden behind the strip: then, its open box.
    const isSeen = heading.checkVisibility();
    const target = isSeen ? heading : document.querySelector<HTMLElement>('.box[aria-current]');
    target?.focus({ preventScroll: isSeen });
    this.isWanted = false;
  }

  left(heading: HTMLElement): void {
    if (this.heading === heading) this.heading = null;
  }
}

/** The heading of a screen. */
@Directive({ selector: 'h1[appHeading]', host: { tabindex: '-1' } })
export class Heading implements OnDestroy {
  private readonly focus = inject(Focus);
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;

  constructor() {
    afterNextRender(() => this.focus.arrived(this.element));
  }

  ngOnDestroy(): void {
    this.focus.left(this.element);
  }
}
