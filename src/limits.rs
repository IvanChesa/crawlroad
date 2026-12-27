//! The numbers behind the rules: how long a title may be, how slow is slow.
//!
//! Each family of rules has its own [`Limit`]s, next to its rules in
//! `src/checks/`. The settings file can change them; [`Limits`] holds what a
//! crawl was judged with.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::explanations::Lang;

/// How a limit is said in the texts of the rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// The number alone; the text says what it counts.
    Number,
    /// Milliseconds, said in seconds: "1.5 seconds".
    Milliseconds,
    /// "4 clicks".
    Clicks,
    /// "2 pages".
    Pages,
    /// Of 1024 bytes: "500 KB".
    Kilobytes,
    /// "7 days".
    Days,
    /// How much two things have in common, from 50 to 100: "90%".
    Percent,
}

/// A number that a rule compares with, and that people can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit {
    /// Its key under `[limits]` in the settings file. In the texts of the
    /// rules, `{name}` stands for its value. Two limits called `x_min` and
    /// `x_max` go together: the first cannot be above the second.
    pub name: &'static str,
    pub default: u64,
    pub unit: Unit,
}

impl Limit {
    pub(crate) const fn new(name: &'static str, default: u64, unit: Unit) -> Self {
        Self {
            name,
            default,
            unit,
        }
    }

    fn say(&self, value: u64, lang: Lang) -> String {
        let (one, many) = match (self.unit, lang) {
            (Unit::Number, _) => return lang.number(value),
            (Unit::Percent, _) => return lang.percent(value),
            (Unit::Milliseconds, Lang::En) => ("second", "seconds"),
            (Unit::Milliseconds, Lang::Es) => ("segundo", "segundos"),
            (Unit::Clicks, Lang::En) => ("click", "clicks"),
            (Unit::Clicks, Lang::Es) => ("clic", "clics"),
            (Unit::Pages, Lang::En) => ("page", "pages"),
            (Unit::Pages, Lang::Es) => ("página", "páginas"),
            (Unit::Kilobytes, _) => ("KB", "KB"),
            (Unit::Days, Lang::En) => ("day", "days"),
            (Unit::Days, Lang::Es) => ("día", "días"),
        };
        let (number, single) = match self.unit {
            Unit::Milliseconds => (
                lang.decimal((value as f64 / 1000.0).to_string()),
                value == 1000,
            ),
            _ => (lang.number(value), value == 1),
        };
        format!("{number} {}", if single { one } else { many })
    }
}

/// The limits of a crawl: the ones that were changed, by name. Any other has
/// its default value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Limits(BTreeMap<Cow<'static, str>, u64>);

impl Limits {
    pub fn get(&self, limit: &Limit) -> u64 {
        self.0.get(limit.name).copied().unwrap_or(limit.default)
    }

    pub fn set(&mut self, limit: &Limit, value: u64) {
        if value == limit.default {
            self.0.remove(limit.name);
        } else {
            self.0.insert(limit.name.into(), value);
        }
    }

    pub fn is_default(&self) -> bool {
        self.0.is_empty()
    }

    /// The limits that are not the default ones, in alphabetical order.
    pub fn changed(&self) -> impl ExactSizeIterator<Item = (&str, u64)> {
        self.0.iter().map(|(name, value)| (&**name, *value))
    }

    /// `text` with the value of each limit where it says `{name}`.
    pub(crate) fn fill(&self, text: &'static str, lang: Lang) -> Cow<'static, str> {
        if !text.contains('{') {
            return Cow::Borrowed(text);
        }
        let mut filled = text.to_string();
        for limit in crate::checks::limits() {
            let mark = format!("{{{}}}", limit.name);
            if filled.contains(&mark) {
                filled = filled.replace(&mark, &limit.say(self.get(limit), lang));
            }
        }
        Cow::Owned(filled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_said_with_their_unit() {
        let say = |unit, value, lang| Limit::new("x", 0, unit).say(value, lang);
        for (unit, value, en, es) in [
            (Unit::Number, 60, "60", "60"),
            (Unit::Milliseconds, 2000, "2 seconds", "2 segundos"),
            (Unit::Milliseconds, 1000, "1 second", "1 segundo"),
            (Unit::Milliseconds, 1500, "1.5 seconds", "1,5 segundos"),
            (Unit::Clicks, 4, "4 clicks", "4 clics"),
            (Unit::Clicks, 1, "1 click", "1 clic"),
            (Unit::Pages, 1, "1 page", "1 página"),
            (Unit::Pages, 20, "20 pages", "20 páginas"),
            (Unit::Kilobytes, 500, "500 KB", "500 KB"),
            (Unit::Days, 1, "1 day", "1 día"),
            (Unit::Days, 7, "7 days", "7 días"),
            (Unit::Percent, 90, "90%", "90 %"),
        ] {
            assert_eq!(say(unit, value, Lang::En), en);
            assert_eq!(say(unit, value, Lang::Es), es);
        }
    }

    #[test]
    fn only_what_was_changed_is_kept() {
        const LIMIT: Limit = Limit::new("x", 5, Unit::Number);
        let mut limits = Limits::default();
        assert_eq!(limits.get(&LIMIT), 5);
        limits.set(&LIMIT, 8);
        assert_eq!(limits.get(&LIMIT), 8);
        assert_eq!(limits.changed().collect::<Vec<_>>(), [("x", 8)]);
        limits.set(&LIMIT, 5);
        assert!(limits.is_default());
    }
}
