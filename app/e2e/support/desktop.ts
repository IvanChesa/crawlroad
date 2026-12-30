import { execFile, spawn } from 'node:child_process';
import { delimiter } from 'node:path';
import { promisify } from 'node:util';

/** What the desktop of each system does, asked from outside of the program. */

const { platform } = process;

async function output(command: string, args: string[]): Promise<string[]> {
  const { stdout } = await promisify(execFile)(command, args, { windowsHide: true }).catch(
    // Some of them answer with an error when they find nothing.
    (error: { stdout?: string }) => ({ stdout: error.stdout ?? '' }),
  );
  return stdout.split(/\r?\n/).filter(Boolean);
}
const powershell = (script: string) =>
  output('powershell', ['-NoProfile', '-NonInteractive', '-Command', script]);
const appleScript = (script: string) => output('osascript', ['-e', script]);
const quoted = (text: string) => `'${text.replaceAll("'", "''")}'`;

/** What a double click on a file does. On a Mac nothing can be said to what is opened. */
export async function doubleClick(file: string, args: string[] = [], bin = ''): Promise<void> {
  if (platform === 'win32') {
    const said = args.length ? `-ArgumentList ${args.map((arg) => quoted(`"${arg}"`))}` : '';
    await powershell(`Start-Process -FilePath ${quoted(file)} ${said}`);
  } else if (platform === 'darwin') {
    await output('open', [file]);
  } else {
    // Without a terminal, as some file managers do.
    const PATH = [bin, process.env['PATH']].filter(Boolean).join(delimiter);
    const env = { ...process.env, PATH };
    spawn(file, args, { detached: true, stdio: 'ignore', env }).unref();
  }
}

/** The programs that are talking to a port of this computer. */
export async function whoTalksTo(port: number): Promise<string[]> {
  if (platform === 'win32') {
    return powershell(
      `Get-NetTCPConnection -State Established -RemotePort ${port} | ` +
        `ForEach-Object { (Get-Process -Id $_.OwningProcess).ProcessName }`,
    );
  }
  const lines = await output('lsof', ['-nP', `-iTCP:${port}`, '-sTCP:ESTABLISHED', '-Fcn']);
  // The name of a program, and then its connections: the program itself is at the other end.
  return lines.filter((line) => line.startsWith('c')).map((line) => line.slice(1));
}

/** The folders that are open in a window. */
export async function foldersOpen(): Promise<string[]> {
  if (platform === 'win32') {
    return powershell(
      `(New-Object -ComObject Shell.Application).Windows() | ` +
        `ForEach-Object { $_.Document.Folder.Self.Path }`,
    );
  }
  if (platform === 'darwin') {
    const [path] = await appleScript(
      'tell application "Finder" to get POSIX path of (target of front window as alias)',
    );
    return path ? [path.replace(/\/$/, '')] : [];
  }
  return output('xdotool', ['search', '--onlyvisible', '--name', '.', 'getwindowname', '%@']);
}

/** The cross of the window where the program was opened. */
export async function closeItsWindow(): Promise<void> {
  if (platform === 'win32') {
    await powershell(
      `Get-Process | Where-Object MainWindowTitle -Like '*Crawlroad*' | ` +
        `Where-Object ProcessName -In 'cmd', 'conhost', 'crawlroad', 'WindowsTerminal' | ` +
        `ForEach-Object { $_.CloseMainWindow() }`,
    );
  } else {
    await output('killall', ['Terminal']);
  }
}
