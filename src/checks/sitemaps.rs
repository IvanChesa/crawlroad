//! The XML sitemaps against what the crawl found.

use serde::{Deserialize, Serialize};

use super::{Family, Issues, Need, ONLY_THE_PAGE, Severity, Site, rule};
use crate::detail::{Answer, Detail, Part, joined};
use crate::explanations::{Lang, sitemaps as texts};

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "noindex-in-sitemap",
            Severity::Error,
            &texts::NOINDEX_IN_SITEMAP,
            &[Need::Sitemaps],
        ),
        rule(
            "sitemap-non-200",
            Severity::Error,
            &texts::SITEMAP_NON_200,
            &[Need::Sitemaps],
        ),
        rule(
            "not-in-sitemap",
            Severity::Notice,
            &texts::NOT_IN_SITEMAP,
            &[Need::Sitemaps],
        ),
        rule(
            "no-sitemap",
            Severity::Notice,
            &texts::NO_SITEMAP,
            ONLY_THE_PAGE,
        ),
    ],
    limits: &[],
    check,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    NoSitemap { tried: Vec<String> },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let Finding::NoSitemap { tried } = self;
        let mut parts = vec![Part::Text(match lang {
            Lang::En => "tried ".into(),
            Lang::Es => "se ha buscado en ".into(),
        })];
        parts.extend(joined(tried, ", "));
        parts
    }
}

fn check(site: &Site, issues: &mut Issues) {
    let listed = |page: &&crate::model::Page| page.internal && page.in_sitemap;
    for page in site.crawl.pages.iter().filter(listed) {
        if !page.blocked_by_robots && page.status != Some(200) {
            issues.add(
                "sitemap-non-200",
                &page.url,
                Detail::Answer {
                    answer: Answer::of(page),
                    redirect_to: page.redirect_to.clone(),
                    linked_from: None,
                },
            );
        }
    }
    for (page, _) in site.html_pages() {
        if page.in_sitemap && page.noindex() {
            issues.add("noindex-in-sitemap", &page.url, Detail::None);
        }
    }

    let sitemaps = &site.crawl.sitemaps;
    if sitemaps.iter().any(|file| file.status == Some(200)) {
        for (page, _) in site.indexable_pages() {
            if !page.in_sitemap {
                issues.add("not-in-sitemap", &page.url, Detail::None);
            }
        }
    } else if !sitemaps.is_empty() {
        let tried = sitemaps.iter().map(|file| file.url.clone()).collect();
        let none = Finding::NoSitemap { tried };
        issues.add("no-sitemap", &site.crawl.seed, Detail::Sitemaps(none));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::analyze;
    use crate::checks::testing::*;

    #[test]
    fn findings() {
        assert_said(&[(
            Detail::Sitemaps(Finding::NoSitemap { tried: path() }),
            "tried https://a.com/1, https://a.com/2",
            "se ha buscado en https://a.com/1, https://a.com/2",
            json!({"tried": ["https://a.com/1", "https://a.com/2"]}),
        )]);
    }

    #[test]
    fn the_sitemap_lists_what_it_should() {
        let mut unlisted = good("https://a.com/unlisted");
        unlisted.in_sitemap = false;
        let mut gone = status("https://a.com/gone", 410);
        gone.in_sitemap = true;
        let issues = analyze(&crawl(vec![unlisted, gone], vec![]));
        assert_eq!(
            codes(&issues, "https://a.com/unlisted"),
            vec!["not-in-sitemap"]
        );
        assert_eq!(
            codes(&issues, "https://a.com/gone"),
            vec!["broken-page", "sitemap-non-200"]
        );
    }
}
