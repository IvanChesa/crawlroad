import { clock, when } from './dates';

it('says when, in the time zone of the crawl', () => {
  const now = new Date(2026, 11, 27, 22, 0);
  expect(when('2026-12-27T20:35:05+01:00', 'en', now)).toBe('today, 20:35');
  expect(when('2026-12-27T20:35:05+01:00', 'es', now)).toBe('hoy, 20:35');
  expect(when('2026-01-02T03:04:05-05:00', 'es', now)).toBe('2 ene 2026, 03:04');
  expect(when('not a date', 'en', now)).toBe('not a date');
});

it('counts the minutes', () => {
  expect([0, 65.9, 3601].map(clock)).toEqual(['0:00', '1:05', '60:01']);
});
