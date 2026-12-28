import {
  Component,
  DestroyRef,
  ElementRef,
  computed,
  effect,
  inject,
  linkedSignal,
  signal,
  untracked,
} from '@angular/core';
import { Api, ApiError } from '../core/api';
import { Checked, CrawlOptions, Refusal } from '../core/api-types';
import { Heading } from '../core/focus';
import { Notices } from '../core/notices';
import { Draft, Start } from '../core/start';
import { RichText } from '../text/text';
import { Words } from '../words/words';
import { readAddress } from './address';
import { FormValues, requestFrom, sentenceOf, valuesFrom } from './form';
import { Options, Wrong } from './options';

const CHECK_MS = 300;

/** An address and one button. One sentence says what will be done, and the options are a step away. */
@Component({
  selector: 'app-new-crawl',
  imports: [Heading, Options, RichText],
  templateUrl: './new-crawl.html',
  host: { class: 'holder' },
})
export class NewCrawl {
  private readonly api = inject(Api);
  private readonly notices = inject(Notices);
  private readonly start = inject(Start);
  private readonly words = inject(Words);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  protected readonly w = this.words.w;

  protected readonly draft = this.start.draft;
  private readonly defaults = computed(() => this.api.about()?.defaults as CrawlOptions);
  protected readonly form = linkedSignal<FormValues>(() =>
    valuesFrom(this.draft()?.request ?? {}, this.defaults()),
  );
  protected readonly isOpen = linkedSignal(() => !!this.draft());
  protected readonly wrong = signal<Wrong | null>(null);
  protected readonly isStarting = signal(false);
  protected readonly checked = signal<Checked | null>(null);

  protected readonly sentence = computed(() => sentenceOf(this.form(), this.w(), this.defaults()));
  /** What has to be written again of the crawl that is repeated. */
  protected readonly missing = computed(() => {
    const draft = this.draft();
    const words = this.w().home.repeat;
    return (draft?.missing ?? []).map((what) =>
      what === 'headers' ? words.headers(draft?.headers.join(', ') ?? '') : words[what],
    );
  });

  constructor() {
    let timer: ReturnType<typeof setTimeout> | undefined;
    effect(() => {
      const [form, isOpen] = [this.form(), this.isOpen()];
      clearTimeout(timer);
      if (isOpen) timer = setTimeout(() => void this.check(form), CHECK_MS);
    });
    inject(DestroyRef).onDestroy(() => {
      clearTimeout(timer);
      // Passwords are not left waiting for somebody to come back.
      this.start.draft.set(null);
    });
    effect(() => {
      const draft = this.draft();
      untracked(() => {
        this.wrong.set(null);
        if (draft) this.focusMissing(draft);
      });
    });
  }

  protected change(change: Partial<FormValues>): void {
    this.form.update((form) => ({ ...form, ...change }));
    // It is being put right.
    if (Object.keys(change).some((name) => name === this.wrong()?.field)) this.wrong.set(null);
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    if (this.isStarting()) return;
    const read = readAddress(this.form().address);
    if ('why' in read) {
      const { home } = this.w();
      if (read.why === 'scheme') this.refuse('address', home.wrongScheme(read.text));
      else this.refuse('address', home.notAnAddress('text' in read ? read.text : ''));
      return;
    }
    this.isStarting.set(true);
    try {
      await this.start.go(requestFrom(this.form(), read.address, this.defaults()));
      this.wrong.set(null);
    } catch (error) {
      if (error instanceof ApiError)
        this.refuse(error.refusal.field ?? 'address', this.said(error));
      else this.notices.failed(error);
    } finally {
      this.isStarting.set(false);
    }
  }

  /** What is wrong, with the number of the line or what it can be. */
  private said(error: ApiError): string {
    const { line, least, most }: Refusal = error.refusal;
    const { home } = this.w();
    const where = line ? home.wrongLine(line) : '';
    const range = least !== undefined && most !== undefined ? home.between(least, most) : '';
    return `${where}${this.notices.reason(error)}${range}`;
  }

  private refuse(field: string, text: string): void {
    this.wrong.set({ field, text });
    if (field !== 'address') this.isOpen.set(true);
    this.focusField(field);
  }

  private focusMissing({ missing }: Draft): void {
    const field = { password: 'user', headers: 'headers', list: 'list', config: '' }[
      missing[0] ?? 'config'
    ];
    this.focusField(field || 'max_urls');
  }

  /** Once it is drawn: it may be among the options, that were folded. */
  private focusField(name: string): void {
    const id = { include: 'only', exclude: 'skip' }[name] ?? name;
    setTimeout(() => {
      const field = this.host.querySelector<HTMLElement>(
        id === 'address' ? '#address' : `#option-${CSS.escape(id)}`,
      );
      field?.focus();
    });
  }

  /** The same crawl as a command, for whoever wants to repeat it in a terminal. */
  private async check(form: FormValues): Promise<void> {
    const read = readAddress(form.address);
    const address = 'address' in read ? read.address : 'https://example.com';
    try {
      const request = requestFrom(form, address, this.defaults());
      const checked = await this.api.post<Checked>('/api/check', request);
      if (form === this.form()) this.checked.set(checked);
    } catch {
      // It is said when somebody tries to start it, and not while it is being written.
    }
  }
}
