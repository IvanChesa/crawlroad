import { Lang } from '../core/api-types';
import enChanges from './report/changes.en';
import esChanges from './report/changes.es';
import enWords from './report/en';
import esWords from './report/es';

type Told = typeof enWords;

/** The application calls a problem a problem, everywhere. The report says finding or issue. */
const problems = {
  en: {
    withFinding: 'with this problem',
    findings: (n: number) => `${n === 1 ? '1 problem' : `${enWords.num(n)} problems`} on this URL`,
    seeAll: (n: number) => `See all ${enWords.num(n)} URLs with this problem`,
    onlyRule: (n: number, title: string) =>
      `Only the ${n === 1 ? 'URL' : `${enWords.num(n)} URLs`} with this problem: ${title}.`,
    label: 'Problems',
    none: enWords.issueFilter.none,
  },
  es: {
    withFinding: 'con este problema',
    findings: (n: number) =>
      `${n === 1 ? '1 problema' : `${esWords.num(n)} problemas`} en esta URL`,
    seeAll: (n: number) => `Ver las ${esWords.num(n)} URL con este problema`,
    onlyRule: (n: number, title: string) =>
      `Solo ${n === 1 ? 'la URL' : `las ${esWords.num(n)} URL`} con este problema: ${title}.`,
    label: 'Problemas',
    none: 'Sin problemas',
  },
};

function adapted(lang: Lang): Told {
  const told = (lang === 'es' ? esWords : enWords) as unknown as Told;
  const { withFinding, findings, seeAll, onlyRule, label, none } = problems[lang];
  return {
    ...told,
    onlyRule,
    sheet: { ...told.sheet, withFinding, findings, seeAll },
    columns: { ...told.columns, issues: { ...told.columns.issues, label } },
    issueFilter: { ...told.issueFilter, none },
  } as Told;
}

export type ReportWords = Told;

const ALL: Record<Lang, ReportWords> = { en: adapted('en'), es: adapted('es') };

export const reportWords = (lang: Lang): ReportWords => ALL[lang];

export type ChangeWords = typeof enChanges;

const CHANGES: Record<Lang, ChangeWords> = {
  en: enChanges,
  es: esChanges as unknown as ChangeWords,
};

/** The words of the report of what changed. */
export const changeWords = (lang: Lang): ChangeWords => CHANGES[lang];
