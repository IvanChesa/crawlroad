//! What a page shows: headings, text, images.

use serde::Serialize;

use super::{Family, Issues, Severity, Site, duplicates, rule};
use crate::detail::{Detail, Part, Tag, cantidad, plural};
use crate::explanations::{Lang, content as texts};

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "duplicate-content",
            Severity::Warning,
            &texts::DUPLICATE_CONTENT,
        ),
        rule("missing-h1", Severity::Warning, &texts::MISSING_H1),
        rule(
            "image-missing-alt",
            Severity::Warning,
            &texts::IMAGE_MISSING_ALT,
        ),
        rule("multiple-h1", Severity::Notice, &texts::MULTIPLE_H1),
    ],
    limits: &[],
    check,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Finding {
    ImagesMissingAlt {
        images_missing_alt: usize,
        image_count: usize,
    },
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let Finding::ImagesMissingAlt {
            images_missing_alt: missing,
            image_count: count,
        } = self;
        vec![Part::Text(match lang {
            Lang::En => format!("{missing} of {}", plural(*count, "image")),
            Lang::Es => format!(
                "{} de {}",
                lang.number(*missing),
                cantidad(*count, "imagen", "imágenes")
            ),
        })]
    }
}

fn check(site: &Site, issues: &mut Issues) {
    for (page, html) in site.html_pages() {
        let url = page.url.as_str();
        match html.h1.len() {
            0 => issues.add("missing-h1", url, Detail::None),
            1 => {}
            count => {
                let tag = Tag::H1;
                issues.add("multiple-h1", url, Detail::Repeated { tag, count });
            }
        }
        if html.images_missing_alt > 0 {
            let images = Finding::ImagesMissingAlt {
                images_missing_alt: html.images_missing_alt,
                image_count: html.image_count,
            };
            issues.add("image-missing-alt", url, Detail::Content(images));
        }
    }
    duplicates(site, issues, "duplicate-content", |html| {
        (html.word_count > 0).then(|| html.content_hash.clone())
    });
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::checks::testing::*;

    #[test]
    fn findings() {
        let images = |images_missing_alt, image_count| {
            Detail::Content(Finding::ImagesMissingAlt {
                images_missing_alt,
                image_count,
            })
        };
        assert_said(&[
            (
                images(1, 1),
                "1 of 1 image",
                "1 de 1 imagen",
                json!({"images_missing_alt": 1, "image_count": 1}),
            ),
            (
                images(2, 7),
                "2 of 7 images",
                "2 de 7 imágenes",
                json!({"images_missing_alt": 2, "image_count": 7}),
            ),
        ]);
    }
}
