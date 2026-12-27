// Chrome without a window, driven over its own protocol. No dependencies.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

export const MOCKUP = pathToFileURL(path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../mockup.html')).href;
const CHROME = process.env.CHROME ?? ['C:/Program Files/Google/Chrome/Application/chrome.exe', '/usr/bin/google-chrome', '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'].find((file) => fs.existsSync(file));
export const sleep = (ms) => new Promise((done) => { setTimeout(done, ms); });

export async function launch() {
  const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'crawlroad-app-'));
  const chrome = spawn(CHROME, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run', '--hide-scrollbars=false', 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
  const address = await new Promise((found, fail) => {
    let said = '';
    chrome.stderr.on('data', (text) => { said += text; const m = /ws:\/\/\S+/.exec(said); if (m) found(m[0]); });
    chrome.once('exit', () => fail(new Error(said)));
  });
  const socket = new WebSocket(address);
  await new Promise((open) => { socket.onopen = open; });
  let last = 0;
  const waiting = new Map(), listeners = new Map();
  socket.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) { const { ok, no } = waiting.get(m.id); waiting.delete(m.id); if (m.error) no(new Error(m.error.message)); else ok(m.result); } else listeners.get(m.sessionId)?.(m.method, m.params);
  };
  const send = (method, params = {}, sessionId) => new Promise((ok, no) => { const id = ++last; waiting.set(id, { ok, no }); socket.send(JSON.stringify({ id, method, params, sessionId })); });

  /** A tab with the mockup in one scene. `problems` collects console errors and requests to the network. */
  async function page({ width = 1440, height = 900, theme = 'light', lang = 'en', scene = 'home', marks = 'no', calm = false, forced = false, touch = false, url = MOCKUP, scale = 1 } = {}) {
    const { targetId } = await send('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true });
    const problems = [], on = (method, params) => send(method, params, sessionId);
    let loaded;
    const load = new Promise((done) => { loaded = done; });
    listeners.set(sessionId, (method, p) => {
      if (method === 'Page.loadEventFired') loaded();
      if (method === 'Runtime.exceptionThrown') problems.push(`exception: ${p.exceptionDetails.exception?.description ?? p.exceptionDetails.text}`);
      if (method === 'Runtime.consoleAPICalled' && ['error', 'warning'].includes(p.type)) problems.push(`console: ${p.args.map((a) => a.value ?? a.description).join(' ')}`);
      if (method === 'Log.entryAdded' && p.entry.level !== 'info') problems.push(`log: ${p.entry.text}`);
      if (method === 'Network.requestWillBeSent' && !/^(data|blob|file):/.test(p.request.url)) problems.push(`request: ${p.request.url}`);
    });
    await Promise.all([on('Page.enable'), on('Runtime.enable'), on('Log.enable'), on('Network.enable')]);
    await on('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: scale, mobile: touch });
    if (touch) await on('Emulation.setTouchEmulationEnabled', { enabled: true });
    await on('Emulation.setFocusEmulationEnabled', { enabled: true });
    await on('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: theme }, { name: 'prefers-reduced-motion', value: calm ? 'reduce' : 'no-preference' }, { name: 'forced-colors', value: forced ? 'active' : 'none' }] });
    await on('Page.navigate', { url: `${url}#scene=${scene}&lang=${lang}&marks=${marks}` });
    await load;
    const run = async (code) => {
      const { result, exceptionDetails } = await on('Runtime.evaluate', { expression: code, awaitPromise: true, returnByValue: true });
      if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
      return result.value;
    };
    const CODES = { Enter: 13, Escape: 27, Tab: 9, ArrowDown: 40, ArrowUp: 38, ArrowLeft: 37, ArrowRight: 39, Home: 36, End: 35, PageDown: 34, PageUp: 33, ' ': 32 };
    return {
      on, run, problems,
      async key(key, modifiers = 0) {
        const base = { key, code: key === ' ' ? 'Space' : key, windowsVirtualKeyCode: CODES[key] ?? key.toUpperCase().charCodeAt(0), modifiers, text: key === 'Enter' ? '\r' : key.length === 1 ? key : undefined };
        await on('Input.dispatchKeyEvent', { type: 'keyDown', ...base });
        await on('Input.dispatchKeyEvent', { type: 'keyUp', ...base, text: undefined });
      },
      type: (text) => on('Input.insertText', { text }),
      async click(x, y) { for (const type of ['mousePressed', 'mouseReleased']) await on('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 }); },
      async shoot(file) { const { data } = await on('Page.captureScreenshot', { format: 'png' }); fs.writeFileSync(file, Buffer.from(data, 'base64')); },
      close: () => send('Target.closeTarget', { targetId }),
    };
  }
  return {
    page,
    async close() { await send('Browser.close').catch(() => {}); if (chrome.exitCode == null) await new Promise((gone) => { chrome.once('exit', gone); }); await sleep(300); fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5 }); },
  };
}
