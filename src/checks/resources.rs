//! The files a page loads.

use serde::Serialize;

use super::{Family, Issues, Severity, Site, rule};
use crate::detail::{Detail, Part, cantidad, plural};
use crate::explanations::{Lang, resources as texts};

pub(super) const FAMILY: Family = Family {
    rules: &[rule(
        "mixed-content",
        Severity::Error,
        &texts::MIXED_CONTENT,
    )],
    limits: &[],
    check,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Finding {
    MixedContent { mixed_content: usize },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let Finding::MixedContent { mixed_content } = self;
        vec![Part::Text(match lang {
            Lang::En => plural(*mixed_content, "http:// resource"),
            Lang::Es => cantidad(*mixed_content, "recurso por HTTP", "recursos por HTTP"),
        })]
    }
}

fn check(site: &Site, issues: &mut Issues) {
    for (page, html) in site.html_pages() {
        if html.mixed_content > 0 {
            let mixed = Finding::MixedContent {
                mixed_content: html.mixed_content,
            };
            issues.add("mixed-content", &page.url, Detail::Resources(mixed));
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::testing::*;

    #[test]
    fn findings() {
        let mixed = |mixed_content| Detail::Resources(Finding::MixedContent { mixed_content });
        assert_said(&[
            (
                mixed(1),
                "1 http:// resource",
                "1 recurso por HTTP",
                json!({"mixed_content": 1}),
            ),
            (
                mixed(2),
                "2 http:// resources",
                "2 recursos por HTTP",
                json!({"mixed_content": 2}),
            ),
        ]);
    }
}
