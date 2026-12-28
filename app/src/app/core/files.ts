import { Injectable, inject, signal } from '@angular/core';
import { Words } from '../words/words';
import { Api } from './api';
import { FileAddress, FileKind, Lang } from './api-types';
import { Notices } from './notices';
import { OpenCrawl } from './open-crawl';

/** What the browser lends of a folder that somebody has chosen. */
interface ChosenFolder {
  name: string;
  getFileHandle(
    name: string,
    options: { create: true },
  ): Promise<{ createWritable(): Promise<WritableStream<Uint8Array>> }>;
}
type PickFolder = (options: { id: string; mode: 'readwrite' }) => Promise<ChosenFolder>;

/**
 * The reports and the tables of the open crawl. The program makes them, and the browser opens or saves
 * them from an address that is only good for that file.
 */
@Injectable({ providedIn: 'root' })
export class Files {
  private readonly api = inject(Api);
  private readonly notices = inject(Notices);
  private readonly open = inject(OpenCrawl);
  private readonly words = inject(Words);

  private readonly pickFolder = (window as unknown as { showDirectoryPicker?: PickFolder })
    .showDirectoryPicker;
  /** Not every browser lets a page write in a folder. */
  readonly canSaveAll = !!this.pickFolder;
  /** How many files of how many, while they are being saved in a folder. */
  readonly saving = signal<{ n: number; total: number } | null>(null);

  private address(file: FileKind, lang: Lang, since?: string): Promise<FileAddress> {
    const crawl = this.open.finished()?.id;
    return this.api.post<FileAddress>('/api/files', { crawl, file, lang, since });
  }

  /** Open a report in another tab. The tab has to be opened in the click, before knowing its address. */
  async show(file: 'report' | 'changes', lang: Lang, since?: string): Promise<void> {
    const tab = window.open('about:blank');
    // The report has words of a crawled site: it has nothing to do with this page.
    if (tab) tab.opener = null;
    try {
      const { url } = await this.address(file, lang, since);
      (tab ?? window).location.href = url;
    } catch (error) {
      tab?.close();
      this.notices.failed(error);
    }
  }

  /** With a link, so that this page stays where it is even if the file cannot be made. */
  async save(file: FileKind, lang: Lang, since?: string): Promise<void> {
    try {
      const { save, name } = await this.address(file, lang, since);
      saveFrom(save, name);
    } catch (error) {
      this.notices.failed(error);
    }
  }

  /** All of them in a folder that the browser asks for. */
  async saveAll(files: readonly FileKind[], lang: Lang): Promise<void> {
    let folder: ChosenFolder;
    try {
      folder = await (this.pickFolder as PickFolder).call(window, {
        id: 'crawlroad',
        mode: 'readwrite',
      });
    } catch {
      return; // Nobody chose one.
    }
    try {
      for (const [i, file] of files.entries()) {
        this.saving.set({ n: i + 1, total: files.length });
        const { save, name } = await this.address(file, lang);
        const { body } = await this.api.open('GET', save);
        const handle = await folder.getFileHandle(name, { create: true });
        await body?.pipeTo(await handle.createWritable());
      }
      this.notices.toast(this.words.w().finish.savedAll(files.length, folder.name));
    } catch (error) {
      this.notices.failed(error);
    } finally {
      this.saving.set(null);
    }
  }

  /** A text that this page has made. */
  saveText(text: string, name: string): void {
    const url = URL.createObjectURL(new Blob([text], { type: 'text/csv' }));
    saveFrom(url, name);
    // The browser needs it until it starts to write.
    setTimeout(() => URL.revokeObjectURL(url), 60_000);
  }
}

function saveFrom(url: string, name: string): void {
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  link.click();
}
