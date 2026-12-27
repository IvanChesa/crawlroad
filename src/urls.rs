//! URL normalisation and scope.

use anyhow::{Context, Result, bail};
use url::{Host, Url};

/// Canonical form used to tell whether two URLs are the same resource:
/// no fragment, no empty query, no user name or password. Scheme and host
/// are already lowercased by the `url` crate, and default ports are dropped.
///
/// A password says who is asking, not what for, and what the crawler records
/// ends up in reports that are handed to other people.
pub fn normalize(mut url: Url) -> Url {
    url.set_fragment(None);
    // These only fail on URLs that cannot carry credentials.
    let _ = url.set_username("");
    let _ = url.set_password(None);
    if url.query() == Some("") {
        url.set_query(None);
    }
    url
}

/// Resolve an `href`/`src` attribute against the page's base URL.
///
/// Returns `None` for anything that is not a web address: `mailto:`,
/// `tel:`, `javascript:`, `data:`, pure `#fragment` links and empty values.
pub fn resolve(base: &Url, href: &str) -> Option<Url> {
    let href = href.trim();
    if href.is_empty() || href.starts_with('#') {
        return None;
    }
    let url = base.join(href).ok()?;
    match url.scheme() {
        "http" | "https" => Some(normalize(url)),
        _ => None,
    }
}

/// `url` without its page number, and the number, when it is one of the pages
/// of a list: `/blog?page=3`, `/blog/page/3/`, `/blog/page-3`. The trailing
/// slash is left out, so that the pages of a list have the same address.
///
/// It goes by the address, so it only knows the usual ways of writing it.
pub fn split_page_number(url: &str) -> (String, Option<u32>) {
    // Longer numbers are identifiers.
    let number = |text: &str| {
        let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        (digits && text.len() <= 5).then(|| text.parse().ok())?
    };
    let word = |text: &str| {
        let text = text.to_ascii_lowercase();
        matches!(text.as_str(), "page" | "pagina" | "p%c3%a1gina" | "pag")
    };

    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    let mut path = path.trim_end_matches('/');
    let mut page = None;

    // In the query: the other parameters stay as they are.
    let mut rest = Vec::new();
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let known =
            word(name) || ["p", "pg", "paged"].contains(&name.to_ascii_lowercase().as_str());
        match number(value) {
            Some(n) if known && page.is_none() => page = Some(n),
            _ => rest.push(pair),
        }
    }

    // At the end of the path: /page/3 or /page-3.
    if page.is_none()
        && let Some((before, last)) = path.rsplit_once('/')
    {
        let at = last
            .find(|c: char| c.is_ascii_digit())
            .unwrap_or(last.len());
        // The digits of the escaped "á" are not the number.
        let at = last.rfind(['-', '_']).map_or(at, |dash| dash + 1);
        let (name, digits) = last.split_at(at);
        if let Some(n) = number(last)
            && let Some((list, name)) = before.rsplit_once('/')
            && word(name)
        {
            (path, page) = (list, Some(n));
        } else if let Some(n) = number(digits)
            && word(name.trim_end_matches(['-', '_']))
        {
            (path, page) = (before, Some(n));
        }
    }

    let mut list = path.trim_end_matches('/').to_string();
    if !rest.is_empty() {
        list.push('?');
        list.push_str(&rest.join("&"));
    }
    (list, page)
}

/// Whether the URL is on the computer that asks for it: `localhost`, its
/// subdomains, 127.0.0.0/8 and ::1.
pub fn is_loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(host)) => {
            let host = host.strip_suffix('.').unwrap_or(host);
            host == "localhost" || host.ends_with(".localhost")
        }
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

pub(crate) fn strip_www(host: &str) -> &str {
    host.strip_prefix("www.").unwrap_or(host)
}

/// Decides which URLs belong to the site being crawled.
///
/// `example.com` and `www.example.com` are the same site. Other subdomains
/// are external unless `include_subdomains` is set.
#[derive(Debug, Clone)]
pub struct Scope {
    host: String,
    include_subdomains: bool,
}

impl Scope {
    pub fn new(seed: &Url, include_subdomains: bool) -> Self {
        Self {
            host: strip_www(seed.host_str().unwrap_or_default()).to_string(),
            include_subdomains,
        }
    }

    pub fn contains(&self, url: &Url) -> bool {
        let Some(host) = url.host_str() else {
            return false;
        };
        let host = strip_www(host);
        if host == self.host {
            return true;
        }
        self.include_subdomains
            && host
                .strip_suffix(self.host.as_str())
                .is_some_and(|rest| rest.ends_with('.'))
    }
}

/// The start URL as a person writes it, which can leave out the `https://`.
pub fn parse_start(input: &str) -> Result<Url> {
    let input = input.trim();
    let with_scheme = if input.contains("://") {
        input.to_string()
    } else {
        format!("https://{input}")
    };
    let url = Url::parse(&with_scheme).with_context(|| format!("'{input}' is not a valid URL"))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        bail!("'{input}' is not an http(s) URL");
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_gets_https_by_default() {
        assert_eq!(
            parse_start("example.com").unwrap().as_str(),
            "https://example.com/"
        );
        assert_eq!(
            parse_start(" http://example.com/a ").unwrap().as_str(),
            "http://example.com/a"
        );
        assert!(parse_start("ftp://example.com").is_err());
        assert!(parse_start("").is_err());
    }

    fn u(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn normalize_drops_fragment_and_empty_query() {
        assert_eq!(
            normalize(u("https://a.com/x?#top")).as_str(),
            "https://a.com/x"
        );
        assert_eq!(
            normalize(u("https://A.com:443/x?b=1#c")).as_str(),
            "https://a.com/x?b=1"
        );
        assert_eq!(normalize(u("http://a.com")).as_str(), "http://a.com/");
    }

    #[test]
    fn pages_of_a_list() {
        for (url, list, page) in [
            ("https://a.com/blog?page=3", "https://a.com/blog", Some(3)),
            ("https://a.com/blog/?Page=3", "https://a.com/blog", Some(3)),
            ("https://a.com/?paged=2", "https://a.com", Some(2)),
            (
                "https://a.com/s?q=x&p=2&c=1",
                "https://a.com/s?q=x&c=1",
                Some(2),
            ),
            ("https://a.com/blog/page/3/", "https://a.com/blog", Some(3)),
            ("https://a.com/pagina/2", "https://a.com", Some(2)),
            ("https://a.com/x/p%C3%A1gina/2", "https://a.com/x", Some(2)),
            ("https://a.com/blog/page-3", "https://a.com/blog", Some(3)),
            ("https://a.com/blog/page3", "https://a.com/blog", Some(3)),
            // Not the page of a list.
            ("https://a.com/", "https://a.com", None),
            ("https://a.com/blog/", "https://a.com/blog", None),
            ("https://a.com/blog/3", "https://a.com/blog/3", None),
            (
                "https://a.com/landing-page-3",
                "https://a.com/landing-page-3",
                None,
            ),
            (
                "https://a.com/post/comment-page-2/",
                "https://a.com/post/comment-page-2",
                None,
            ),
            (
                "https://a.com/?page=about",
                "https://a.com?page=about",
                None,
            ),
            ("https://a.com/?p=1234567", "https://a.com?p=1234567", None),
            ("https://a.com/?id=3", "https://a.com?id=3", None),
        ] {
            assert_eq!(split_page_number(url), (list.into(), page), "{url}");
        }
    }

    #[test]
    fn normalize_drops_credentials() {
        assert_eq!(
            normalize(u("https://ana:s3cret@a.com/x")).as_str(),
            "https://a.com/x"
        );
        assert_eq!(
            normalize(u("https://ana@a.com/")).as_str(),
            "https://a.com/"
        );
    }

    #[test]
    fn loopback_hosts() {
        for local in [
            "http://localhost/",
            "http://localhost:4173/a",
            "http://LOCALHOST./",
            "http://shop.localhost/",
            "http://127.0.0.1:8080/",
            "http://127.9.8.7/",
            "http://[::1]:3000/",
        ] {
            assert!(is_loopback(&u(local)), "{local}");
        }
        for remote in [
            "http://example.com/",
            "http://localhost.example.com/",
            "http://notlocalhost/",
            "http://128.0.0.1/",
            "http://192.168.1.10/",
            "http://127.0.0.1.example.com/",
            "http://[::2]/",
        ] {
            assert!(!is_loopback(&u(remote)), "{remote}");
        }
    }

    #[test]
    fn resolve_handles_relative_and_rejects_non_web() {
        let base = u("https://a.com/dir/page.html");
        assert_eq!(
            resolve(&base, "other").unwrap().as_str(),
            "https://a.com/dir/other"
        );
        assert_eq!(
            resolve(&base, "/root#x").unwrap().as_str(),
            "https://a.com/root"
        );
        assert_eq!(
            resolve(&base, "//b.com/z").unwrap().as_str(),
            "https://b.com/z"
        );
        assert_eq!(
            resolve(&base, " ../up ").unwrap().as_str(),
            "https://a.com/up"
        );
        for bad in [
            "",
            "#top",
            "mailto:a@b.c",
            "tel:+34600",
            "javascript:void(0)",
            "data:image/png;base64,AA",
        ] {
            assert!(resolve(&base, bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn scope_treats_www_as_same_site() {
        let scope = Scope::new(&u("https://www.example.com/"), false);
        assert!(scope.contains(&u("https://example.com/a")));
        assert!(scope.contains(&u("http://www.example.com/a")));
        assert!(!scope.contains(&u("https://blog.example.com/")));
        assert!(!scope.contains(&u("https://notexample.com/")));
    }

    #[test]
    fn scope_can_include_subdomains() {
        let scope = Scope::new(&u("https://example.com/"), true);
        assert!(scope.contains(&u("https://blog.example.com/")));
        assert!(!scope.contains(&u("https://badexample.com/")));
    }
}
