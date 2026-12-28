import { Component, computed, inject, input, output } from '@angular/core';
import { Api } from '../core/api';
import { Checked, CrawlOptions } from '../core/api-types';
import { RichText } from '../text/text';
import { Words } from '../words/words';
import { Field } from './field';
import { FormValues } from './form';
import { Choice, Tick } from './tick';

/** What is wrong with a field, in words. */
export interface Wrong {
  field: string;
  text: string;
}

/** The options of a new crawl. */
@Component({
  selector: 'app-options',
  imports: [Choice, Field, RichText, Tick],
  templateUrl: './options.html',
  host: { class: 'options', id: 'options' },
})
export class Options {
  readonly form = input.required<FormValues>();
  readonly wrong = input<Wrong | null>(null);
  /** What the program says of the crawl, to show it as a command. */
  readonly checked = input<Checked | null>(null);
  readonly changed = output<Partial<FormValues>>();

  private readonly api = inject(Api);
  protected readonly w = inject(Words).w;
  protected readonly o = computed(() => this.w().options);
  protected readonly defaults = computed(() => this.api.about()?.defaults as CrawlOptions);
  protected readonly patterns = computed(() => {
    const { include, exclude, what } = this.form();
    if (what === 'list' || (!include.length && !exclude.length)) return '';
    return this.o().patternsText(include.join(' '), exclude.join(' '));
  });

  protected errorOf(...names: string[]): string {
    const wrong = this.wrong();
    return wrong && names.includes(wrong.field) ? wrong.text : '';
  }

  protected set(change: Partial<FormValues>): void {
    this.changed.emit(change);
  }
}
