import { ChangedProblem, ChangedUrl, ChangesData, Severity } from '../core/api-types';
import { SEVERITIES } from './crawl';

/** What happened to the problems of a check: how many of its rows, and on which URLs. */
export interface Fate {
  code: string;
  severity: Severity;
  title: string;
  count: number;
  urls: ReadonlySet<string>;
}

/** What changed between two crawls, ready to be drawn. */
export interface Comparison {
  /** The crawl that it is compared with. */
  since: string;
  data: ChangesData;
  /** By check, the most serious first. */
  fresh: Fate[];
  solved: Fate[];
  byUrl: ReadonlyMap<string, ChangedUrl>;
}

const seriousness = (severity: Severity): number => SEVERITIES.indexOf(severity);

function fatesOf(data: ChangesData, rows: readonly ChangedProblem[]): Fate[] {
  const fates = new Map<number, Fate & { urls: Set<string> }>();
  for (const [rule, url] of rows) {
    const [code, severity, title] = data.rules[rule];
    const fate = fates.get(rule) ?? { code, severity, title, count: 0, urls: new Set<string>() };
    fate.count++;
    const changed = data.urls[url];
    if (changed) fate.urls.add(changed.u);
    fates.set(rule, fate);
  }
  return [...fates.values()].sort((a, b) => seriousness(a.severity) - seriousness(b.severity));
}

export const comparisonOf = (since: string, data: ChangesData): Comparison => ({
  since,
  data,
  fresh: fatesOf(data, data.problems.new),
  solved: fatesOf(data, data.problems.solved),
  byUrl: new Map(data.urls.map((url) => [url.u, url])),
});

/** How many problems of each severity are new, were solved and go on. */
export function scoreOf({ data, fresh, solved }: Comparison): Record<Severity, number[]> {
  const total = (fates: Fate[], severity: Severity) =>
    fates.reduce((n, fate) => n + (fate.severity === severity ? fate.count : 0), 0);
  const still = (severity: Severity) =>
    data.problems.still.reduce(
      (n, [rule, count]) => n + (data.rules[rule][1] === severity ? count : 0),
      0,
    );
  const row = (severity: Severity) => [
    total(fresh, severity),
    total(solved, severity),
    still(severity),
  ];
  return { error: row('error'), warning: row('warning'), notice: row('notice') };
}

/** The ways of coming into the road. The other steps leave it. */
const COMING = ['back', 'added', 'appeared', 'inunknown'];
export const isComing = (step: string): boolean => COMING.includes(step);

/**
 * How many pages can be indexed after each step. It starts with the ones of the first crawl and ends
 * with the ones of the second.
 */
export function totalsOf(data: ChangesData): number[] {
  let total = data.counts.start;
  return data.steps.map((step) => (total += (isComing(step.k) ? 1 : -1) * step.list.length));
}
