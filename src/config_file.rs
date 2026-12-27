//! `crawlroad.toml`: the settings that go with a site rather than with one
//! crawl of it.
//!
//! Anything in the file that is not understood is an error: a setting that is
//! misspelled and ignored would give a wrong report without a word.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::Deserialize;
use toml::Value;

use crate::checks::{self, RULES};
use crate::config::Config;
use crate::extract::Extraction;
use crate::limits::{Limits, Unit};
use crate::suggest::did_you_mean;

/// Its name. It is looked for in the current folder, and nowhere else.
pub const CONFIG_FILE: &str = concat!(env!("CARGO_PKG_NAME"), ".toml");

/// The file as it is written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Contents {
    #[serde(default)]
    exclude: Vec<String>,
    #[serde(default)]
    limits: BTreeMap<String, Value>,
    #[serde(default)]
    rules: BTreeMap<String, Value>,
    /// In the order of the file, which is that of the columns.
    #[serde(default)]
    extract: toml::Table,
}

/// The file, checked.
#[derive(Debug, Default)]
pub struct ConfigFile {
    pub exclude: Vec<Regex>,
    pub limits: Limits,
    /// Codes of the rules that are turned off, in the order of [`RULES`].
    pub disabled_rules: Vec<&'static str>,
    pub extract: Extraction,
}

impl ConfigFile {
    /// Read the file at `path` or, without one, [`CONFIG_FILE`] in the current
    /// folder if it is there.
    pub fn load(path: Option<&Path>) -> Result<Option<Self>> {
        let file = path.unwrap_or(Path::new(CONFIG_FILE));
        let text = match fs::read_to_string(file) {
            Err(error) if path.is_none() && error.kind() == ErrorKind::NotFound => return Ok(None),
            text => text.with_context(|| format!("could not read {}", file.display()))?,
        };
        let parsed = Self::parse(&text).with_context(|| file.display().to_string())?;
        Ok(Some(parsed))
    }

    pub fn parse(text: &str) -> Result<Self> {
        let contents: Contents = toml::from_str(text)?;
        let mut file = Self::default();

        for pattern in &contents.exclude {
            let regex = Regex::new(pattern)
                .with_context(|| format!("'{pattern}' in exclude is not a valid regex"))?;
            file.exclude.push(regex);
        }

        for (name, value) in &contents.limits {
            let Some(limit) = checks::limits().find(|limit| limit.name == name) else {
                let names: Vec<_> = checks::limits().map(|limit| limit.name).collect();
                bail!(
                    "there is no limit called '{name}'.{}\nThe limits are: {}.",
                    did_you_mean(name, names.iter().copied()),
                    names.join(", ")
                );
            };
            match value.as_integer().map(u64::try_from) {
                Some(Ok(value)) if limit.unit == Unit::Percent && !(50..=100).contains(&value) => {
                    bail!("the limit '{name}' has to be from 50 to 100, not {value}")
                }
                Some(Ok(value)) => file.limits.set(limit, value),
                _ => bail!("the limit '{name}' has to be a whole number, 0 or more, not {value}"),
            }
        }
        for min in checks::limits() {
            let Some(what) = min.name.strip_suffix("_min") else {
                continue;
            };
            let pair = format!("{what}_max");
            if let Some(max) = checks::limits().find(|limit| limit.name == pair) {
                let (least, most) = (file.limits.get(min), file.limits.get(max));
                if least > most {
                    bail!(
                        "the limit '{}' ({least}) is above '{pair}' ({most})",
                        min.name
                    );
                }
            }
        }

        for (code, value) in &contents.rules {
            if checks::rule_for(code).is_none() {
                bail!(
                    "there is no rule called '{code}'.{}\nRun '{} explain' to see every rule.",
                    did_you_mean(code, RULES.iter().map(|rule| rule.code)),
                    crate::NAME
                );
            }
            if value.as_bool().is_none() {
                bail!("the rule '{code}' has to be true or false, not {value}");
            }
        }
        file.disabled_rules = RULES
            .iter()
            .map(|rule| rule.code)
            .filter(|code| contents.rules.get(*code).and_then(Value::as_bool) == Some(false))
            .collect();
        file.extract = Extraction::from_table(&contents.extract)?;
        Ok(file)
    }

    /// Put what the file says in `cfg`.
    pub fn apply(self, cfg: &mut Config) {
        cfg.config_file = true;
        cfg.exclude = self.exclude;
        cfg.limits = self.limits;
        cfg.disabled_rules = self.disabled_rules;
        cfg.extract = self.extract;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::metadata::{TITLE_MAX, TITLE_MIN};

    fn error(text: &str) -> String {
        format!("{:#}", ConfigFile::parse(text).unwrap_err())
    }

    #[test]
    fn everything_it_can_say() {
        let file = ConfigFile::parse(
            r#"
            exclude = ['/tag/', '\?sort=']

            [limits]
            title_max = 65

            [rules]
            noindex = false
            missing-h1 = false
            multiple-h1 = true
            "#,
        )
        .unwrap();
        let patterns: Vec<_> = file.exclude.iter().map(Regex::as_str).collect();
        assert_eq!(patterns, ["/tag/", r"\?sort="]);
        assert_eq!(file.limits.get(&TITLE_MAX), 65);
        assert_eq!(file.limits.get(&TITLE_MIN), 20);
        assert_eq!(file.disabled_rules, ["missing-h1", "noindex"]);
    }

    /// The example of the README works, and its table has every limit.
    #[test]
    fn the_documentation_is_right() {
        let readme = include_str!("../README.md");
        let example = readme.split("```toml").nth(1).expect("an example");
        let file = ConfigFile::parse(example.split("```").next().unwrap()).unwrap();
        assert!(!file.exclude.is_empty() && !file.disabled_rules.is_empty());
        assert_eq!(file.limits.get(&TITLE_MAX), 65);
        for limit in checks::limits() {
            assert!(
                readme.contains(&format!("`{}`", limit.name)),
                "{}",
                limit.name
            );
        }
    }

    #[test]
    fn an_empty_file_changes_nothing() {
        // PowerShell puts a mark at the start of the files it writes.
        for text in ["", "# nothing yet\n", "\u{feff}[limits]\n"] {
            let file = ConfigFile::parse(text).unwrap();
            assert!(file.exclude.is_empty() && file.disabled_rules.is_empty());
            assert!(file.limits.is_default());
        }
    }

    #[test]
    fn what_is_not_understood_is_an_error() {
        for (text, parts) in [
            (
                "exlude = []",
                &["line 1", "unknown field `exlude`", "`exclude`"][..],
            ),
            ("exclude = '/tag/'", &["line 1", "expected a sequence"]),
            ("exclude = ['(']", &["'(' in exclude is not a valid regex"]),
            ("[limits", &["line 1"]),
            (
                "[limits]\ntitle-maxx = 65",
                &["no limit called 'title-maxx'", "Did you mean 'title_max'"],
            ),
            (
                "[limits]\nexclude = []",
                &["no limit called 'exclude'", "title_min, title_max"],
            ),
            (
                "[limits]\ntitle_max = '65'",
                &["'title_max' has to be a whole number", "65"],
            ),
            ("[limits]\ntitle_max = -1", &["whole number", "-1"]),
            ("[limits]\ntitle_max = 6.5", &["whole number", "6.5"]),
            (
                "[limits]\nnear_duplicate_percent = 110",
                &["'near_duplicate_percent'", "from 50 to 100, not 110"],
            ),
            (
                "[limits]\ntitle_min = 61",
                &["'title_min' (61) is above 'title_max' (60)"],
            ),
            (
                "[rules]\nmising-h1 = false",
                &["no rule called 'mising-h1'", "Did you mean 'missing-h1'"],
            ),
            (
                "[rules]\nmissing-h1 = 'off'",
                &["'missing-h1' has to be true or false", "off"],
            ),
        ] {
            let error = error(text);
            for part in parts {
                assert!(error.contains(part), "{text}: '{part}' not in: {error}");
            }
        }
    }
}
