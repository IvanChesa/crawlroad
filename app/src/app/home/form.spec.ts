import { CrawlOptions } from '../core/api-types';
import { en } from '../words/en';
import { FormValues, requestFrom, sentenceOf, valuesFrom } from './form';

const defaults: CrawlOptions = {
  what: 'site',
  list: '',
  max_urls: 10000,
  max_depth: null,
  only: [],
  skip: [],
  include: [],
  exclude: [],
  subdomains: false,
  at_once: 5,
  pause_ms: 0,
  timeout_secs: 20,
  sitemaps: true,
  resources: true,
  external: false,
  robots: true,
  user: '',
  password: '',
  headers: '',
  user_agent: 'crawlroad/0.1.0',
};
const form = (changes: Partial<FormValues> = {}) => ({ ...valuesFrom({}, defaults), ...changes });
const asked = (changes: Partial<FormValues>) =>
  requestFrom(form(changes), 'https://a.example', defaults);

it('starts as the program does, and asks for the same', () => {
  const request = asked({});
  expect(request).toMatchObject({ what: 'site', max_urls: 10000, at_once: 5, external: false });
  expect(request).not.toHaveProperty('user_agent');
  expect(request).not.toHaveProperty('max_depth');
});

it('knows the speeds by their numbers', () => {
  expect(valuesFrom({ at_once: 1, pause_ms: 500 }, defaults).speed).toBe('gentle');
  expect(valuesFrom({ at_once: 2, pause_ms: 0 }, defaults).speed).toBe('own');
  expect(asked({ speed: 'gentle', at_once: '9' })).toMatchObject({ at_once: 1, pause_ms: 500 });
  expect(asked({ speed: 'own', at_once: '9' })).toMatchObject({ at_once: 9, pause_ms: 0 });
});

it('leaves out what a list or a sitemap cannot have', () => {
  const written = { max_depth: '3', external: true, only: '/a', include: ['x'], skip: '/b' };
  const list = asked({ ...written, what: 'list', list: '/one' });
  expect(list).toMatchObject({ list: '/one', external: false });
  for (const name of ['max_depth', 'only', 'include', 'skip'])
    expect(list).not.toHaveProperty(name);
  const sitemap = asked({ ...written, what: 'sitemap' });
  expect(sitemap).toMatchObject({ only: ['/a'], include: ['x'], external: false });
  expect(sitemap).not.toHaveProperty('max_depth');
});

it('lets the program say what is wrong with a number', () => {
  expect(asked({ max_urls: 'many' }).max_urls).toBe(-1);
  expect(asked({ max_depth: '1.5' }).max_depth).toBe(-1);
  expect(asked({ max_depth: '0' }).max_depth).toBe(0);
});

it('keeps the exact patterns of the crawl that is repeated', () => {
  const again = valuesFrom({ include: ['^/shop'], exclude: ['\\?p='] }, defaults);
  expect(requestFrom(again, 'https://a.example', defaults)).toMatchObject({
    include: ['^/shop'],
    exclude: ['\\?p='],
  });
});

it('says in a sentence what will be done', () => {
  expect(sentenceOf(form(), en, defaults)).toBe(
    'The whole site, up to 10,000 URLs, 5 requests at once. Obeys robots.txt. Also checks CSS, scripts and fonts.',
  );
  const list = form({ what: 'list', only: '/a', external: true, resources: false, robots: false });
  expect(sentenceOf(list, en, defaults)).toBe(
    'Only the addresses of a list, up to 10,000 URLs, 5 requests at once. Ignores robots.txt.',
  );
});
