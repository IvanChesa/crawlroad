//! What the crawler records. Nothing here judges; see `checks` for that.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};

use crate::config::Settings;
use crate::extract::Extracted;
use crate::json_ld::{InvalidBlock, Items};
use crate::main_text::MainText;
use crate::saved::present;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkKind {
    /// `<a href>`
    Anchor,
    /// `<img src>`
    Image,
}

impl LinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LinkKind::Anchor => "anchor",
            LinkKind::Image => "image",
        }
    }
}

/// A link as found in the HTML, already resolved to an absolute URL.
#[derive(Debug, Clone)]
pub struct Link {
    pub url: String,
    pub kind: LinkKind,
    /// Anchor text, or the `alt` text for images.
    pub text: String,
    /// What else the page calls it: see [`Edge::other_texts`].
    pub other_texts: Vec<String>,
    pub nofollow: bool,
}

/// A link between two URLs of the crawl. When a page links several times to
/// the same URL, it is the first of those links, and the last two fields have
/// what the others add.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: LinkKind,
    pub text: String,
    pub nofollow: bool,
    /// Whether `to` is inside the crawled site.
    pub internal: bool,
    /// What else the page calls this URL: the `alt`, `aria-label` or `title`
    /// of the link, and the texts of its other links to the same URL. Only
    /// the ones that say something, once each, up to [`OTHER_TEXTS_MAX`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other_texts: Vec<String>,
    /// This link is `nofollow`, but the page has another one to the same URL
    /// that is not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub also_followed: bool,
}

/// More names than this for one URL on one page say nothing new.
pub const OTHER_TEXTS_MAX: usize = 10;

impl Edge {
    /// Add another link of the same page to the same URL.
    pub fn merge(&mut self, link: Link) {
        self.also_followed |= self.nofollow && !link.nofollow;
        for text in std::iter::once(link.text).chain(link.other_texts) {
            add_name(&mut self.other_texts, &self.text, text);
        }
    }

    /// What the page calls the URL. Empty when it says nothing at all.
    pub fn name(&self) -> &str {
        self.names().next().unwrap_or_default()
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&self.text)
            .chain(&self.other_texts)
            .map(String::as_str)
            .filter(|text| !text.is_empty())
    }
}

/// Add `name` to the other names of a link whose text is `text`, if it is new.
pub(crate) fn add_name(others: &mut Vec<String>, text: &str, name: String) {
    if !name.is_empty() && name != text && others.len() < OTHER_TEXTS_MAX && !others.contains(&name)
    {
        others.push(name);
    }
}

/// An address of the same page for another language or region.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Hreflang {
    /// The code as it was written.
    pub lang: String,
    pub href: String,
}

/// A file that a page needs to be seen, other than its images.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoadKind {
    Stylesheet,
    Script,
    Font,
}

impl LoadKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LoadKind::Stylesheet => "stylesheet",
            LoadKind::Script => "script",
            LoadKind::Font => "font",
        }
    }
}

/// A file that a page or a style sheet loads, already resolved to an absolute
/// URL.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Load {
    pub url: String,
    pub kind: LoadKind,
}

/// Who loads a style sheet, a script or a font.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loaded {
    pub kind: LoadKind,
    /// The pages that load it, by themselves or through a style sheet.
    pub pages: usize,
    /// The first of them, in alphabetical order.
    pub example: String,
    /// The style sheet that names it, when no page does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stylesheet: Option<String>,
}

/// The three places where hreflang annotations can be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HreflangSource {
    /// `<link rel="alternate" hreflang>`
    Html,
    /// The `Link` header of the answer.
    Header,
    /// `<xhtml:link>` in the sitemap entry of the page.
    Sitemap,
}

/// `<meta http-equiv="refresh">`: what a page does by itself after a while.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetaRefresh {
    /// How long it waits.
    pub seconds: u32,
    /// Where it goes. The page itself, when it only reloads.
    pub url: String,
}

/// Everything read from the HTML of one page.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HtmlData {
    #[serde(deserialize_with = "present")]
    pub title: Option<String>,
    pub title_count: usize,
    #[serde(deserialize_with = "present")]
    pub description: Option<String>,
    pub description_count: usize,
    #[serde(deserialize_with = "present")]
    pub meta_robots: Option<String>,
    #[serde(deserialize_with = "present")]
    pub canonical: Option<String>,
    pub canonical_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta_refresh: Option<MetaRefresh>,
    pub h1: Vec<String>,
    pub h2_count: usize,
    #[serde(deserialize_with = "present")]
    pub lang: Option<String>,
    pub has_viewport: bool,
    /// The ones in the HTML. See [`Page::hreflang`] for all of them.
    pub hreflang: Vec<Hreflang>,
    pub word_count: usize,
    pub image_count: usize,
    pub images_missing_alt: usize,
    pub json_ld_count: usize,
    /// The types in the JSON-LD, without repeating them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub json_ld_types: Vec<String>,
    /// The JSON-LD blocks that cannot be read, up to 20.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub json_ld_invalid: Vec<InvalidBlock>,
    /// The ones that are too large or too deep to be checked.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub json_ld_unchecked: usize,
    /// What the rules look at.
    #[serde(skip)]
    pub json_ld_items: Items,
    pub has_open_graph: bool,
    /// `http://` resources loaded by an `https://` page.
    pub mixed_content: usize,
    /// Hash of the visible text, to spot pages with identical content.
    pub content_hash: String,
    /// The text without menus nor footer, to compare it with other pages.
    #[serde(skip)]
    pub main_text: MainText,
    /// The sentence with which it says that what was asked for is not there.
    #[serde(skip)]
    pub not_found: Option<String>,
    /// Distinct internal / external `<a>` targets.
    pub internal_links: usize,
    pub external_links: usize,
    /// Moved into [`Edge`]s by the crawler.
    #[serde(skip)]
    pub links: Vec<Link>,
    /// Style sheets, scripts and fonts. The crawler turns them into
    /// [`Page::loaded`] of each file.
    #[serde(skip)]
    pub loads: Vec<Load>,
}

fn is_zero(value: &usize) -> bool {
    *value == 0
}

/// One URL the crawler knows about.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Page {
    pub url: String,
    pub internal: bool,
    /// Clicks from the start URL. `None` when the URL was only found in a
    /// sitemap or in an hreflang annotation (nothing links to it), and always
    /// when the crawl does not follow links.
    #[serde(deserialize_with = "present")]
    pub depth: Option<u32>,
    #[serde(deserialize_with = "present")]
    pub status: Option<u16>,
    /// Why the request failed, when it did.
    #[serde(deserialize_with = "present")]
    pub error: Option<String>,
    #[serde(deserialize_with = "present")]
    pub content_type: Option<String>,
    #[serde(deserialize_with = "present")]
    pub redirect_to: Option<String>,
    /// Time until the response headers arrived.
    #[serde(deserialize_with = "present")]
    pub response_ms: Option<u64>,
    #[serde(deserialize_with = "present")]
    pub size_bytes: Option<u64>,
    /// Not requested because robots.txt forbids it.
    pub blocked_by_robots: bool,
    pub in_sitemap: bool,
    #[serde(deserialize_with = "present")]
    pub x_robots_tag: Option<String>,
    /// How much the links of the site point to this page; the average is 1.
    /// Only for the pages that were read, and when links are followed. See
    /// [`crate::link_graph`].
    pub link_score: Option<f64>,
    /// hreflang annotations in the `Link` header.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hreflang_header: Vec<Hreflang>,
    /// hreflang annotations in the entry of this URL in the sitemaps.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hreflang_sitemap: Vec<Hreflang>,
    /// Canonicals in the `Link` header. See [`Page::canonical`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub canonical_header: Vec<String>,
    /// `Content-Encoding`: how the answer was compressed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_encoding: Option<String>,
    /// Bytes of a compressed answer as it travelled. `size_bytes` is what is
    /// inside, and only for what was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transferred_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<String>,
    /// Seconds that a browser can keep the answer without asking again, from
    /// `Cache-Control` or `Expires`. `None` when they do not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_for_secs: Option<u64>,
    /// Who loads this URL, when it is a style sheet, a script or a font.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loaded: Option<Loaded>,
    /// The fields of the settings file, for a page that was read.
    #[serde(default, skip_serializing_if = "Extracted::is_empty")]
    pub extracted: Extracted,
    #[serde(deserialize_with = "present")]
    pub html: Option<HtmlData>,
}

impl Page {
    pub fn is_redirect(&self) -> bool {
        matches!(self.status, Some(300..=399)) && self.redirect_to.is_some()
    }

    /// Where whoever asks for this URL is sent before seeing anything: by a
    /// redirect or by a meta refresh that does not wait. It can be the same URL.
    pub fn sent_to(&self) -> Option<&str> {
        if self.is_redirect() {
            return self.redirect_to.as_deref();
        }
        let refresh = self.html.as_ref()?.meta_refresh.as_ref()?;
        (refresh.seconds == 0).then_some(refresh.url.as_str())
    }

    /// Whether nobody gets to read this page, because it sends everybody to
    /// another one.
    pub fn is_passed_over(&self) -> bool {
        self.sent_to().is_some_and(|url| url != self.url)
    }

    pub fn is_broken(&self) -> bool {
        matches!(self.status, Some(400..=599)) || (self.status.is_none() && self.error.is_some())
    }

    /// A page of the site that answered 200 and whose HTML could not be read to
    /// the end. What it seems to lack may be in the rest.
    pub fn is_unreadable(&self) -> bool {
        let html = self.is_type("text/html") || self.is_type("application/xhtml+xml");
        self.internal
            && self.status == Some(200)
            && self.error.is_some()
            && html
            && self.loaded.is_none()
    }

    /// The hreflang annotations of the page, wherever they are. The same one
    /// can be in more than one place.
    pub fn hreflang(&self) -> impl Iterator<Item = (HreflangSource, &Hreflang)> {
        let html = self.html.iter().flat_map(|html| &html.hreflang);
        html.map(|found| (HreflangSource::Html, found))
            .chain(
                self.hreflang_header
                    .iter()
                    .map(|found| (HreflangSource::Header, found)),
            )
            .chain(
                self.hreflang_sitemap
                    .iter()
                    .map(|found| (HreflangSource::Sitemap, found)),
            )
    }

    /// The canonical of the page: the one in its HTML or, without it, the one
    /// in the `Link` header.
    pub fn canonical(&self) -> Option<&str> {
        let in_html = self.html.as_ref().and_then(|h| h.canonical.as_deref());
        in_html.or(self.canonical_header.first().map(String::as_str))
    }

    /// Whether the content type is this one, such as `text/html`. With a final
    /// slash, any of its family: `image/`.
    pub fn is_type(&self, wanted: &str) -> bool {
        let found = self.content_type.as_deref().unwrap_or_default();
        let found = found.split(';').next().unwrap_or_default().trim();
        if wanted.ends_with('/') {
            found
                .get(..wanted.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(wanted))
        } else {
            found.eq_ignore_ascii_case(wanted)
        }
    }

    /// `noindex` (or `none`) in the meta robots tag or the X-Robots-Tag header.
    pub fn noindex(&self) -> bool {
        self.told("noindex")
    }

    /// `nofollow` (or `none`) in the same places: no link of the page counts.
    pub fn nofollow(&self) -> bool {
        self.told("nofollow")
    }

    fn told(&self, directive: &str) -> bool {
        let meta = self.html.as_ref().and_then(|h| h.meta_robots.as_deref());
        [meta, self.x_robots_tag.as_deref()]
            .into_iter()
            .flatten()
            .any(|directives| has_directive(directives, directive))
    }

    /// Whether a search engine could index this URL, and if not, why.
    pub fn indexability(&self) -> (bool, &'static str) {
        if self.blocked_by_robots {
            return (false, "blocked by robots.txt");
        }
        if self.is_redirect() {
            return (false, "redirect");
        }
        match self.status {
            None => return (false, "request failed"),
            Some(200) => {}
            Some(_) => return (false, "non-200 status"),
        }
        if self.noindex() {
            return (false, "noindex");
        }
        if self.is_unreadable() {
            return (false, "unreadable answer");
        }
        if self.canonical().is_some_and(|url| url != self.url) {
            return (false, "canonicalised");
        }
        if self.is_passed_over() {
            return (false, "meta refresh");
        }
        (true, "")
    }
}

fn has_directive(directives: &str, wanted: &str) -> bool {
    directives
        .split([',', ':'])
        .map(str::trim)
        .any(|d| d.eq_ignore_ascii_case(wanted) || d.eq_ignore_ascii_case("none"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SitemapFile {
    pub url: String,
    #[serde(deserialize_with = "present")]
    pub status: Option<u16>,
    pub is_index: bool,
    /// Entries listed in this file.
    pub entries: usize,
    #[serde(deserialize_with = "present")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RobotsInfo {
    pub url: String,
    /// HTTP status of robots.txt; `None` when it was not requested or the
    /// request failed.
    #[serde(deserialize_with = "present")]
    pub status: Option<u16>,
    #[serde(deserialize_with = "present")]
    pub crawl_delay_secs: Option<f32>,
}

/// The full record of a crawl.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawlResult {
    pub seed: String,
    /// When the crawl started, in the time zone of the computer that ran it:
    /// `2026-12-23T12:00:16+01:00`.
    pub started: String,
    pub settings: Settings,
    /// The command that repeats this crawl. See [`Settings::command`].
    pub command: String,
    /// What the settings file has to say for `command` to repeat this crawl.
    /// Left out when the command is enough.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<String>,
    pub pages: Vec<Page>,
    pub edges: Vec<Edge>,
    #[serde(deserialize_with = "present")]
    pub robots: Option<RobotsInfo>,
    pub sitemaps: Vec<SitemapFile>,
    /// Distinct in-scope URLs listed across all sitemaps.
    pub sitemap_urls: usize,
    /// What the site answered to an address that does not exist. `None` when it
    /// was not asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_page: Option<Page>,
    /// The `Strict-Transport-Security` header of each host that sends it over
    /// HTTPS.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hsts: BTreeMap<String, String>,
    #[serde(serialize_with = "as_secs", deserialize_with = "from_secs")]
    pub duration: Duration,
    /// `max_pages` was reached before the site was fully crawled.
    pub truncated: bool,
    /// Stopped by the user (Ctrl-C).
    pub interrupted: bool,
}

fn as_secs<S: serde::Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_f64((d.as_secs_f64() * 100.0).round() / 100.0)
}

fn from_secs<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
    // It can be a number that is not a time, such as -1.
    Duration::try_from_secs_f64(f64::deserialize(d)?).map_err(D::Error::custom)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok_page() -> Page {
        Page {
            url: "https://a.com/".into(),
            internal: true,
            status: Some(200),
            html: Some(HtmlData::default()),
            ..Page::default()
        }
    }

    #[test]
    fn indexable_by_default() {
        assert_eq!(ok_page().indexability(), (true, ""));
    }

    #[test]
    fn noindex_from_meta_or_header() {
        let mut p = ok_page();
        p.html.as_mut().unwrap().meta_robots = Some("NOINDEX, follow".into());
        assert_eq!(p.indexability(), (false, "noindex"));

        let mut p = ok_page();
        p.x_robots_tag = Some("googlebot: none".into());
        assert_eq!(p.indexability(), (false, "noindex"));

        let mut p = ok_page();
        p.html.as_mut().unwrap().meta_robots = Some("index, nofollow".into());
        assert!(p.indexability().0);
    }

    #[test]
    fn an_answer_that_cannot_be_read() {
        let mut p = ok_page();
        p.content_type = Some("text/html; charset=utf-8".into());
        assert!(!p.is_unreadable());
        p.error = Some("bad response body: unknown compression 'zstd'".into());
        p.html = None;
        assert!(p.is_unreadable());
        assert_eq!(p.indexability(), (false, "unreadable answer"));
        // Of an image only its size was wanted.
        p.content_type = Some("image/png".into());
        assert!(!p.is_unreadable());
    }

    #[test]
    fn nofollow_from_meta_or_header() {
        let mut p = ok_page();
        assert!(!p.nofollow());
        p.html.as_mut().unwrap().meta_robots = Some("index, NoFollow".into());
        assert!(p.nofollow() && !p.noindex());

        let mut p = ok_page();
        p.x_robots_tag = Some("googlebot: none".into());
        assert!(p.nofollow());
    }

    #[test]
    fn links_to_the_same_url_are_told_together() {
        let link = |text: &str, others: &[&str], nofollow| Link {
            url: "https://a.com/shoes".into(),
            kind: LinkKind::Anchor,
            text: text.into(),
            other_texts: others.iter().map(ToString::to_string).collect(),
            nofollow,
        };
        let mut edge = Edge {
            from: "https://a.com/".into(),
            to: "https://a.com/shoes".into(),
            kind: LinkKind::Anchor,
            text: String::new(),
            nofollow: true,
            internal: true,
            other_texts: Vec::new(),
            also_followed: false,
        };
        assert_eq!(edge.name(), "");
        edge.merge(link("", &[], true));
        assert!(!edge.also_followed && edge.name().is_empty());
        edge.merge(link("Shoes", &["All the shoes"], false));
        edge.merge(link("Shoes", &[], true));
        // The first link stays as it was; the rest is what the others add.
        assert!(edge.nofollow && edge.also_followed && edge.text.is_empty());
        assert_eq!(edge.other_texts, ["Shoes", "All the shoes"]);
        assert_eq!(edge.name(), "Shoes");
        for i in 0..50 {
            edge.merge(link(&format!("Name {i}"), &[], false));
        }
        assert_eq!(edge.other_texts.len(), OTHER_TEXTS_MAX);
    }

    #[test]
    fn canonical_elsewhere_is_not_indexable() {
        let mut p = ok_page();
        p.html.as_mut().unwrap().canonical = Some("https://a.com/other".into());
        assert_eq!(p.indexability(), (false, "canonicalised"));
        p.html.as_mut().unwrap().canonical = Some("https://a.com/".into());
        assert!(p.indexability().0);
    }

    #[test]
    fn a_page_that_sends_people_on_is_not_indexable() {
        let to = |seconds, url: &str| {
            let mut p = ok_page();
            let url = url.into();
            p.html.as_mut().unwrap().meta_refresh = Some(MetaRefresh { seconds, url });
            p
        };
        let at_once = to(0, "https://a.com/new");
        assert_eq!(at_once.sent_to(), Some("https://a.com/new"));
        assert!(at_once.is_passed_over());
        assert_eq!(at_once.indexability(), (false, "meta refresh"));
        // This one can be read.
        assert_eq!(to(5, "https://a.com/new").sent_to(), None);
        assert!(to(5, "https://a.com/new").indexability().0);
        let itself = to(0, "https://a.com/");
        assert_eq!(itself.sent_to(), Some("https://a.com/"));
        assert!(!itself.is_passed_over() && itself.indexability().0);
    }

    #[test]
    fn the_canonical_can_be_in_the_header() {
        let mut p = ok_page();
        p.canonical_header = vec!["https://a.com/other".into()];
        assert_eq!(p.indexability(), (false, "canonicalised"));
        // What the page says of itself goes first.
        p.html.as_mut().unwrap().canonical = Some("https://a.com/".into());
        assert_eq!(p.canonical(), Some("https://a.com/"));
        assert!(p.indexability().0);
        // A PDF has no other place for it.
        p.html = None;
        assert_eq!(p.indexability(), (false, "canonicalised"));
    }

    #[test]
    fn content_types() {
        let mut p = ok_page();
        assert!(!p.is_type("text/html") && !p.is_type("image/"));
        p.content_type = Some("Text/HTML; charset=utf-8".into());
        assert!(p.is_type("text/html") && !p.is_type("text/css"));
        p.content_type = Some("image/svg+xml".into());
        assert!(p.is_type("image/") && !p.is_type("image/svg"));
    }
}
