//! Internal linking: how the pages of the site are reached.

use serde::Serialize;

use super::{Family, Issues, Severity, Site, rule};
use crate::detail::{Detail, Part, cantidad, plural};
use crate::explanations::{Lang, links as texts};
use crate::limits::{Limit, Unit};

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule("orphan-page", Severity::Warning, &texts::ORPHAN_PAGE),
        rule("deep-page", Severity::Notice, &texts::DEEP_PAGE),
    ],
    limits: &[DEEP_CLICKS],
    check,
};

pub(crate) const DEEP_CLICKS: Limit = Limit::new("deep_clicks", 4, Unit::Clicks);

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Finding {
    Deep { depth: u32 },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let Finding::Deep { depth } = self;
        let depth = *depth as usize;
        vec![Part::Text(match lang {
            Lang::En => format!("{} from the start page", plural(depth, "click")),
            Lang::Es => format!(
                "a {} de la página de inicio",
                cantidad(depth, "clic", "clics")
            ),
        })]
    }
}

fn check(site: &Site, issues: &mut Issues) {
    let deep_clicks = site.limits.get(&DEEP_CLICKS);
    for (page, _) in site.html_pages() {
        let url = page.url.as_str();
        match page.depth {
            Some(depth) if u64::from(depth) > deep_clicks => {
                let deep = Finding::Deep { depth };
                issues.add("deep-page", url, Detail::Links(deep));
            }
            None if page.in_sitemap && !site.redirect_targets.contains(url) => {
                issues.add("orphan-page", url, Detail::None);
            }
            _ => {}
        }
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
            Detail::Links(Finding::Deep { depth: 6 }),
            "6 clicks from the start page",
            "a 6 clics de la página de inicio",
            json!({"depth": 6}),
        )]);
    }

    #[test]
    fn orphans_are_listed_but_not_linked() {
        let mut orphan = good("https://a.com/orphan");
        orphan.depth = None;
        let issues = analyze(&crawl(vec![orphan], vec![]));
        assert_eq!(codes(&issues, "https://a.com/orphan"), vec!["orphan-page"]);
    }
}
