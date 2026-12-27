//! What a page says about itself: title, description, language, viewport.

use serde::{Deserialize, Serialize};

use super::addresses::{CASE, PARAMETERS, SLASH};
use super::{Family, Issues, Need, ONLY_THE_PAGE, Severity, Site, duplicates, rule};
use crate::detail::{Detail, Part, Tag, cantidad};
use crate::explanations::{Lang, metadata as texts};
use crate::limits::{Limit, Unit};
use crate::saved::present;

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "missing-title",
            Severity::Error,
            &texts::MISSING_TITLE,
            ONLY_THE_PAGE,
        ),
        rule(
            "duplicate-title",
            Severity::Warning,
            &texts::DUPLICATE_TITLE,
            &[
                Need::WholeSite,
                Need::Rule(CASE),
                Need::Rule(SLASH),
                Need::Rule(PARAMETERS),
            ],
        ),
        rule(
            "duplicate-description",
            Severity::Warning,
            &texts::DUPLICATE_DESCRIPTION,
            &[
                Need::WholeSite,
                Need::Rule(CASE),
                Need::Rule(SLASH),
                Need::Rule(PARAMETERS),
            ],
        ),
        rule(
            "multiple-titles",
            Severity::Warning,
            &texts::MULTIPLE_TITLES,
            ONLY_THE_PAGE,
        ),
        rule(
            "multiple-descriptions",
            Severity::Warning,
            &texts::MULTIPLE_DESCRIPTIONS,
            ONLY_THE_PAGE,
        ),
        rule(
            "missing-description",
            Severity::Warning,
            &texts::MISSING_DESCRIPTION,
            ONLY_THE_PAGE,
        ),
        rule(
            "missing-lang",
            Severity::Warning,
            &texts::MISSING_LANG,
            ONLY_THE_PAGE,
        ),
        rule(
            "missing-viewport",
            Severity::Warning,
            &texts::MISSING_VIEWPORT,
            ONLY_THE_PAGE,
        ),
        rule(
            "title-too-long",
            Severity::Notice,
            &texts::TITLE_TOO_LONG,
            &[Need::Limit(TITLE_MAX)],
        ),
        rule(
            "title-too-short",
            Severity::Notice,
            &texts::TITLE_TOO_SHORT,
            &[Need::Limit(TITLE_MIN)],
        ),
        rule(
            "description-too-long",
            Severity::Notice,
            &texts::DESCRIPTION_TOO_LONG,
            &[Need::Limit(DESCRIPTION_MAX)],
        ),
        rule(
            "description-too-short",
            Severity::Notice,
            &texts::DESCRIPTION_TOO_SHORT,
            &[Need::Limit(DESCRIPTION_MIN)],
        ),
    ],
    limits: &[TITLE_MIN, TITLE_MAX, DESCRIPTION_MIN, DESCRIPTION_MAX],
    check,
};

pub(crate) const TITLE_MIN: Limit = Limit::new("title_min", 20, Unit::Number);
pub(crate) const TITLE_MAX: Limit = Limit::new("title_max", 60, Unit::Number);
pub(crate) const DESCRIPTION_MIN: Limit = Limit::new("description_min", 70, Unit::Number);
pub(crate) const DESCRIPTION_MAX: Limit = Limit::new("description_max", 160, Unit::Number);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    /// A text that is too long or too short.
    Length {
        characters: usize,
        #[serde(deserialize_with = "present")]
        text: Option<String>,
    },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let Finding::Length { characters, text } = self;
        let length = match lang {
            Lang::En => format!("{characters} characters"),
            Lang::Es => cantidad(*characters, "carácter", "caracteres"),
        };
        match text {
            None => vec![Part::Text(length)],
            Some(text) => vec![Part::Text(format!("{length}: ")), Part::Quote(text)],
        }
    }
}

fn check(site: &Site, issues: &mut Issues) {
    let [title_min, title_max, description_min, description_max] =
        [TITLE_MIN, TITLE_MAX, DESCRIPTION_MIN, DESCRIPTION_MAX]
            .map(|limit| site.limits.get(&limit));

    for (page, html) in site.html_pages() {
        let url = page.url.as_str();
        match &html.title {
            None => issues.add("missing-title", url, Detail::None),
            Some(title) => {
                let characters = title.chars().count();
                let length = || {
                    Detail::Metadata(Finding::Length {
                        characters,
                        text: Some(title.clone()),
                    })
                };
                if characters as u64 > title_max {
                    issues.add("title-too-long", url, length());
                } else if (characters as u64) < title_min {
                    issues.add("title-too-short", url, length());
                }
            }
        }
        match &html.description {
            None => issues.add("missing-description", url, Detail::None),
            Some(description) => {
                let characters = description.chars().count();
                let length = Detail::Metadata(Finding::Length {
                    characters,
                    text: None,
                });
                if characters as u64 > description_max {
                    issues.add("description-too-long", url, length);
                } else if (characters as u64) < description_min {
                    issues.add("description-too-short", url, length);
                }
            }
        }
        for (code, tag, count) in [
            ("multiple-titles", Tag::Title, html.title_count),
            (
                "multiple-descriptions",
                Tag::Description,
                html.description_count,
            ),
        ] {
            if count > 1 {
                issues.add(code, url, Detail::Repeated { tag, count });
            }
        }
        if html.lang.is_none() {
            issues.add("missing-lang", url, Detail::None);
        }
        if !html.has_viewport {
            issues.add("missing-viewport", url, Detail::None);
        }
    }

    duplicates(site, issues, "duplicate-title", true, |_, html| {
        html.title.as_ref().map(|title| title.to_lowercase())
    });
    duplicates(site, issues, "duplicate-description", true, |_, html| {
        html.description.as_ref().map(|text| text.to_lowercase())
    });
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::analyze;
    use crate::checks::testing::*;

    fn length(characters: usize, text: Option<&str>) -> Detail {
        Detail::Metadata(Finding::Length {
            characters,
            text: text.map(String::from),
        })
    }

    #[test]
    fn findings() {
        assert_said(&[
            (
                length(1, Some("A")),
                "1 characters: A",
                "1 carácter: A",
                json!({"characters": 1, "text": "A"}),
            ),
            (
                length(5, Some("Title")),
                "5 characters: Title",
                "5 caracteres: Title",
                json!({"characters": 5, "text": "Title"}),
            ),
            (
                length(200, None),
                "200 characters",
                "200 caracteres",
                json!({"characters": 200, "text": null}),
            ),
        ]);
    }

    #[test]
    fn urls_and_quotes_are_kept_apart() {
        assert_eq!(
            length(23, Some("See https://b.com/, now")).parts(Lang::En),
            vec![
                Part::Text("23 characters: ".into()),
                Part::Quote("See https://b.com/, now"),
            ]
        );
    }

    #[test]
    fn duplicates_only_count_indexable_pages() {
        let mut a = good("https://a.com/a");
        let mut b = good("https://a.com/b");
        let mut c = good("https://a.com/c");
        for page in [&mut a, &mut b, &mut c] {
            page.html.as_mut().unwrap().title = Some("The very same title on every page".into());
        }
        c.html.as_mut().unwrap().meta_robots = Some("noindex".into());
        let issues = analyze(&crawl(vec![a, b, c], vec![]));
        assert_eq!(codes(&issues, "https://a.com/a"), vec!["duplicate-title"]);
        assert_eq!(codes(&issues, "https://a.com/b"), vec!["duplicate-title"]);
        assert_eq!(
            codes(&issues, "https://a.com/c"),
            vec!["noindex-in-sitemap", "noindex"]
        );
    }

    /// Google says that the pages of a list can share their title.
    #[test]
    fn the_pages_of_a_list_can_share_their_title() {
        let found = |paths: &[&str]| -> Vec<(String, String)> {
            let pages = paths.iter().map(|path| {
                let mut page = good(&format!("https://a.com{path}"));
                let html = page.html.as_mut().unwrap();
                html.title = Some("All the articles of the blog".into());
                html.description = Some("d".repeat(100));
                html.h1 = vec![format!("Heading of {path}")];
                page
            });
            let issues = analyze(&crawl(pages.collect(), vec![]));
            let code = |issue: &&crate::checks::Issue| issue.code == "duplicate-title";
            let titles = issues.iter().filter(code).count();
            assert_eq!(titles * 2, issues.len(), "{issues:?}");
            let short = |text: &str| text.replace("https://a.com", "");
            issues
                .iter()
                .filter(code)
                .map(|issue| (short(&issue.url), short(&issue.detail)))
                .collect()
        };
        let says = |url: &str, detail: &str| (url.to_string(), detail.to_string());
        assert!(found(&["/blog", "/blog?page=2", "/blog?page=3"]).is_empty());
        assert!(found(&["/blog/page/1/", "/blog/page/2/"]).is_empty());
        // Another page has the same: it counts for all of them.
        assert_eq!(
            found(&["/blog", "/blog?page=2", "/news"]),
            [
                says("/blog", "shared with 1 other page, e.g. /news"),
                says("/blog?page=2", "shared with 1 other page, e.g. /news"),
                says("/news", "shared with 2 other pages, e.g. /blog"),
            ]
        );
        // Two pages without a number, although their URLs are almost the same.
        assert_eq!(
            found(&["/blog", "/blog/", "/blog/page/2"]),
            [
                says("/blog", "shared with 1 other page, e.g. /blog/"),
                says("/blog/", "shared with 1 other page, e.g. /blog"),
            ]
        );
    }

    #[test]
    fn lengths_are_compared_with_the_limits_of_the_crawl() {
        let url = "https://a.com/";
        let mut page = good(url);
        let html = page.html.as_mut().unwrap();
        html.title = Some("t".repeat(62));
        html.description = Some("d".repeat(65));
        let mut crawl = crawl(vec![page], vec![]);
        assert_eq!(
            codes(&analyze(&crawl), url),
            vec!["title-too-long", "description-too-short"]
        );
        let limits = &mut crawl.settings.limits;
        limits.set(&TITLE_MAX, 62);
        limits.set(&DESCRIPTION_MIN, 65);
        assert!(codes(&analyze(&crawl), url).is_empty());
        let limits = &mut crawl.settings.limits;
        limits.set(&TITLE_MIN, 63);
        limits.set(&DESCRIPTION_MAX, 64);
        assert_eq!(
            codes(&analyze(&crawl), url),
            vec!["title-too-short", "description-too-long"]
        );
    }
}
