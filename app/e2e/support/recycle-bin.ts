import { readFile, readdir, rm } from 'node:fs/promises';
import { join, parse } from 'node:path';
import { Program } from './program';

/** What the program put in the Recycle Bin, and nothing else of what there is there. */
interface Recycled {
  /** Where it was. */
  from: string;
  /** What it takes in the Recycle Bin. */
  files: string[];
}

/**
 * On Linux the program of a test has a Recycle Bin of its own. On Windows there is only the one of the
 * user: each thing in it has a small file, `$I…`, that says where it was, and another one with the same
 * name, `$R…`, that is the thing.
 */
export async function recycledBy(program: Program): Promise<Recycled[]> {
  const found = process.platform === 'win32' ? await inWindows(program) : await inLinux(program);
  return found.filter(({ from }) => from.startsWith(program.home));
}

export async function takeOut(recycled: Recycled[]): Promise<void> {
  for (const file of recycled.flatMap(({ files }) => files)) {
    await rm(file, { recursive: true, force: true });
  }
}

async function inLinux({ home }: Program): Promise<Recycled[]> {
  const trash = join(home, 'data/Trash');
  return Promise.all(
    (await names(join(trash, 'info'))).map(async (name) => {
      const info = join(trash, 'info', name);
      const path = /^Path=(.*)$/m.exec(await readFile(info, 'utf8'))?.[1] ?? '';
      const thing = join(trash, 'files', name.replace(/\.trashinfo$/, ''));
      return { from: decodeURIComponent(path), files: [thing, info] };
    }),
  );
}

async function inWindows({ home }: Program): Promise<Recycled[]> {
  const bins = join(parse(home).root, '$Recycle.Bin');
  const found: Recycled[] = [];
  for (const user of await names(bins)) {
    for (const name of await names(join(bins, user))) {
      if (!name.startsWith('$I')) continue;
      const info = join(bins, user, name);
      // Before the path there are a version, a size, a date and how long the path is.
      const text = await readFile(info).catch(() => Buffer.alloc(0));
      const from = text.subarray(28).toString('utf16le').replace(/\0.*$/s, '');
      found.push({ from, files: [join(bins, user, `$R${name.slice(2)}`), info] });
    }
  }
  return found;
}

/** Nothing where there is no folder, or where it is of another user. */
const names = (folder: string): Promise<string[]> => readdir(folder).catch(() => []);
