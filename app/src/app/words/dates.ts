import { KeptCrawl, Lang } from '../core/api-types';
import type { AppWords } from './words';

const MONTHS: Record<Lang, string[]> = {
  en: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
  es: ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sept', 'oct', 'nov', 'dic'],
};
const TODAY: Record<Lang, string> = { en: 'today', es: 'hoy' };

/**
 * "today, 19:12" or "23 Dec 2026, 12:00". A date is told in the time zone in which the crawl ran, as
 * it is written, and not in the one of the browser.
 */
export function when(iso: string, lang: Lang, now = new Date()): string {
  const parts = /^(\d{4})-(\d\d)-(\d\d)T(\d\d:\d\d)/.exec(iso);
  if (!parts) return iso;
  const [, year, month, day, time] = parts;
  const isToday =
    Number(year) === now.getFullYear() &&
    Number(month) === now.getMonth() + 1 &&
    Number(day) === now.getDate();
  if (isToday) return `${TODAY[lang]}, ${time}`;
  return `${Number(day)} ${MONTHS[lang][Number(month) - 1]} ${year}, ${time}`;
}

export const capital = (text: string): string => text.charAt(0).toUpperCase() + text.slice(1);

/** What a crawl is called in a list: when it was made, and how it ended when that matters. */
export function crawlName(crawl: KeptCrawl, w: AppWords, lang: Lang): string {
  const cut = crawl.truncated ? 'limit' : crawl.interrupted ? 'stopped' : '';
  const date = capital(when(crawl.started, lang));
  return w.top.crawlName(date, crawl.summary.internal_urls, cut, crawl.note);
}

/** "1:05", for a time that goes on. */
export const clock = (seconds: number): string =>
  `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, '0')}`;
