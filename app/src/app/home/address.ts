/** Why it is not an address. The program has the last word: this only saves a trip. */
export type WrongAddress = { why: 'empty' } | { why: 'scheme' | 'shape'; text: string };

const LOCAL = /^localhost(:|\/|$)|^127\.|^\[/;
const HOST = /^[^.]+(\.[^.]+)+$|^localhost$|^\[/;

/** What somebody writes as the address of a site: `https://` is added, or `http://` for this computer. */
export function readAddress(written: string): { address: string } | WrongAddress {
  const text = written.trim();
  if (!text) return { why: 'empty' };
  const hasScheme = /^[a-z][a-z0-9+.-]*:\/\//i.test(text);
  const full = hasScheme ? text : `${LOCAL.test(text) ? 'http' : 'https'}://${text}`;
  const url = URL.canParse(full) ? new URL(full) : null;
  if (url && !/^https?:$/.test(url.protocol)) return { why: 'scheme', text: url.protocol };
  if (!url || /\s/.test(text) || !HOST.test(url.hostname)) return { why: 'shape', text };
  return { address: full };
}
