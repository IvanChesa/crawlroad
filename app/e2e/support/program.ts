import { ChildProcess, spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdir, mkdtemp, realpath, rm } from 'node:fs/promises';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

export const ROOT = resolve(import.meta.dirname, '../../..');
export const EXE = process.platform === 'win32' ? '.exe' : '';

/** Without `CRAWLROAD_BIN` it is the one of this repository, that is built before the tests. */
export const isOwnProgram = !process.env['CRAWLROAD_BIN'] && !process.env['CRAWLROAD_PACKAGE'];
const BIN = process.env['CRAWLROAD_BIN'] ?? join(ROOT, `target/debug/crawlroad${EXE}`);

/** A line with an address that works once. */
const ADDRESS = /^\s*(http:\/\/127\.0\.0\.1:\d+\/#\S+)$/m;

/**
 * The real program, with a folder of its own. It never sees the one of the user, nor what the user has
 * open: `--folder` and `--state` are always there.
 */
export class Program {
  /** Everything of this program is in here. */
  readonly home: string;
  readonly folder: string;
  /** What it says when it starts. */
  address = '';
  private process: ChildProcess | null = null;
  private port = 0;

  private constructor(home: string) {
    this.home = home;
    this.folder = join(home, 'Crawlroad');
  }

  static async create(): Promise<Program> {
    // On a Mac the temporary folder is behind a link.
    const home = await mkdtemp(join(await realpath(tmpdir()), 'crawlroad-e2e-'));
    await mkdir(join(home, 'data'));
    return new Program(home);
  }

  /** Open it, or open it again: at the same port, as when somebody uses the usual one. */
  async open(env: NodeJS.ProcessEnv = {}): Promise<string> {
    this.port ||= await freePort();
    this.process = this.run(env);
    this.address = await addressFrom(this.process);
    return this.address;
  }

  /** What a second `crawlroad ui` gives: the address of another page of the same program. */
  async anotherPage(): Promise<string> {
    return addressFrom(this.run());
  }

  /** The way it ends, once it has: 0 if it closed as it should. */
  async ended(): Promise<number | null> {
    const { process } = this;
    if (process?.exitCode === null && process.signalCode === null) await once(process, 'exit');
    return process?.exitCode ?? null;
  }

  /** Without a chance to say anything. */
  async kill(): Promise<void> {
    this.process?.kill('SIGKILL');
    await this.ended();
  }

  async remove(): Promise<void> {
    await this.kill();
    await rm(this.home, { recursive: true, force: true, maxRetries: 10 });
  }

  private run(env: NodeJS.ProcessEnv = {}): ChildProcess {
    const [port, state] = [String(this.port), join(this.home, 'state')];
    const args = ['--no-browser', '--port', port, '--folder', this.folder, '--state', state];
    // On Linux the Recycle Bin is in the data of the user.
    return start(BIN, args, { XDG_DATA_HOME: join(this.home, 'data'), ...env });
  }
}

export const start = (program: string, args: string[], env: NodeJS.ProcessEnv = {}): ChildProcess =>
  spawn(program, ['ui', ...args], {
    env: { ...process.env, ...env },
    stdio: ['ignore', 'pipe', 'pipe'],
    windowsHide: true,
  });

/** What it says when it opens. */
export async function addressFrom(program: ChildProcess): Promise<string> {
  let said = '';
  return new Promise((found, fail) => {
    const listen = (text: Buffer) => {
      said += text.toString();
      const address = ADDRESS.exec(said)?.[1];
      if (address) found(address);
    };
    program.stdout?.on('data', listen);
    program.stderr?.on('data', listen);
    program.once('error', fail);
    program.once('close', () => fail(new Error(`The program ended without an address:\n${said}`)));
  });
}

/**
 * Each worker looks in its own numbers, and out of the ones that the systems give to whoever asks for
 * any: a program that is opened again has to find its port free.
 */
let nextPort = 21_000 + 100 * Number(process.env['TEST_PARALLEL_INDEX'] ?? 0);

async function freePort(): Promise<number> {
  for (;;) {
    const port = nextPort++;
    const probe = createServer();
    const isFree = await new Promise<boolean>((answer) => {
      probe.once('error', () => answer(false));
      probe.listen(port, '127.0.0.1', () => answer(true));
    });
    if (!isFree) continue;
    await new Promise((closed) => probe.close(closed));
    return port;
  }
}
