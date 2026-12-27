//! End-to-end: crawl a small site served from this process.

mod common;

use std::collections::HashMap;
use std::future::pending;

use common::{Reply, Site, html, serve};
use crawlroad::checks::{self, Issue};
use crawlroad::config::Config;
use crawlroad::crawler::crawl;
use crawlroad::model::{CrawlResult, HreflangSource, Page};
use url::Url;

async fn demo_site() -> Site {
    serve(|addr| {
        HashMap::from([
            (
                "/",
                html(
                    "Home page of the demo site",
                    "",
                    r##"<a href="/a">A</a> <a href="/a#again">A again</a> <a href="/b">B</a>
                        <a href="/c">C</a> <a href="/old">Old</a> <a href="/missing">Missing</a>
                        <a href="/private/x">Private</a> <a href="#top">Top</a>
                        <a href="mailto:me@example.com">Mail</a>
                        <a href="http://localhost:9/external">External</a>
                        <img src="/img.png">"##,
                ),
            ),
            ("/a", html("One title shared by two pages", "", r#"<p>Page A.</p><a href="/">Home</a>"#)),
            ("/c", html("One title shared by two pages", "", "<p>Page C.</p>")),
            (
                "/b",
                html("A page that should not be indexed", r#"<meta name="robots" content="noindex">"#, "<p>Page B.</p>"),
            ),
            ("/old", Reply::Redirect(301, "/mid")),
            ("/mid", Reply::Redirect(302, "/a")),
            ("/img.png", Reply::Body("image/png", "not really a png".into())),
            (
                "/orphan",
                html("A page nobody links to at all", "", r#"<a href="/hidden">Hidden</a>"#),
            ),
            ("/hidden", html("Reachable only from the orphan", "", "")),
            ("/private/x", html("Must never be requested", "", "")),
            (
                "/robots.txt",
                Reply::Body(
                    "text/plain",
                    format!("User-agent: *\nDisallow: /private/\n\nSitemap: http://{addr}/sitemap.xml\n"),
                ),
            ),
            (
                "/sitemap.xml",
                Reply::Body(
                    "application/xml",
                    format!(
                        "<urlset><url><loc>http://{addr}/</loc></url><url><loc>http://{addr}/a</loc></url>\
                         <url><loc>http://{addr}/b</loc></url><url><loc>http://{addr}/c</loc></url>\
                         <url><loc>http://{addr}/orphan</loc></url></urlset>"
                    ),
                ),
            ),
        ])
    })
    .await
}

async fn run(site: &Site, configure: impl FnOnce(&mut Config)) -> (CrawlResult, Vec<Issue>) {
    let mut cfg = Config::new(Url::parse(&site.url("/")).unwrap());
    configure(&mut cfg);
    let result = crawl(cfg, pending(), |_| {}).await.unwrap();
    let issues = checks::analyze(&result);
    (result, issues)
}

fn page<'a>(result: &'a CrawlResult, url: &str) -> &'a Page {
    result
        .pages
        .iter()
        .find(|p| p.url == url)
        .unwrap_or_else(|| panic!("{url} was not crawled"))
}

fn has(issues: &[Issue], code: &str, url: &str) -> bool {
    issues.iter().any(|i| i.code == code && i.url == url)
}

#[tokio::test]
async fn crawls_the_whole_site_and_finds_its_problems() {
    let site = demo_site().await;
    let (result, issues) = run(&site, |_| {}).await;

    // What was fetched, and how.
    assert_eq!(page(&result, &site.url("/")).depth, Some(0));
    assert_eq!(page(&result, &site.url("/")).status, Some(200));
    assert_eq!(page(&result, &site.url("/a")).depth, Some(1));
    assert_eq!(page(&result, &site.url("/missing")).status, Some(404));
    let old = page(&result, &site.url("/old"));
    assert_eq!(old.status, Some(301));
    assert_eq!(old.redirect_to.as_deref(), Some(site.url("/mid").as_str()));
    assert_eq!(page(&result, &site.url("/mid")).status, Some(302));
    let image = page(&result, &site.url("/img.png"));
    assert_eq!(image.status, Some(200));
    assert!(image.html.is_none());

    // robots.txt is obeyed: recorded, never requested.
    assert!(page(&result, &site.url("/private/x")).blocked_by_robots);
    assert_eq!(site.hits("/private/x"), 0);

    // The sitemap adds the page nobody links to, without following it.
    assert_eq!(result.sitemap_urls, 5);
    let orphan = page(&result, &site.url("/orphan"));
    assert_eq!(orphan.depth, None);
    assert!(orphan.in_sitemap);
    assert_eq!(site.hits("/hidden"), 0);

    // Every URL is requested exactly once, and external links are left alone.
    for path in [
        "/", "/a", "/b", "/c", "/old", "/mid", "/missing", "/img.png", "/orphan",
    ] {
        assert_eq!(site.hits(path), 1, "{path}");
    }
    assert_eq!(result.pages.len(), 10);
    assert!(result.pages.iter().all(|p| p.internal));
    assert!(!result.truncated && !result.interrupted);

    // Link bookkeeping on the home page: /a twice counts once.
    let home = page(&result, &site.url("/")).html.as_ref().unwrap();
    assert_eq!(home.internal_links, 6);
    assert_eq!(home.external_links, 1);

    // The problems.
    assert!(has(&issues, "broken-page", &site.url("/missing")));
    assert!(has(&issues, "redirect-chain", &site.url("/old")));
    assert!(has(&issues, "internal-redirect-link", &site.url("/old")));
    assert!(has(&issues, "duplicate-title", &site.url("/a")));
    assert!(has(&issues, "duplicate-title", &site.url("/c")));
    assert!(has(&issues, "noindex-in-sitemap", &site.url("/b")));
    assert!(has(&issues, "orphan-page", &site.url("/orphan")));
    assert!(has(&issues, "blocked-by-robots", &site.url("/private/x")));
    assert!(has(&issues, "image-missing-alt", &site.url("/")));
    assert!(!has(&issues, "orphan-page", &site.url("/a")));
    assert!(
        !issues
            .iter()
            .any(|i| i.code == "no-sitemap" || i.code == "no-robots-txt")
    );
}

#[tokio::test]
async fn redirect_loops_linked_from_a_page_are_found() {
    let site = serve(|_| {
        HashMap::from([
            (
                "/",
                html(
                    "Links straight into redirect loops",
                    "",
                    r#"<a href="/y">Loop of two</a> <a href="/self">Loop of one</a>
                        <a href="/old">Chain</a>"#,
                ),
            ),
            ("/x", Reply::Redirect(301, "/y")),
            ("/y", Reply::Redirect(301, "/x")),
            // The fragment is not part of what the server is asked for.
            ("/self", Reply::Redirect(302, "/self#again")),
            ("/old", Reply::Redirect(301, "/mid")),
            ("/mid", Reply::Redirect(301, "/")),
        ])
    })
    .await;
    let (_, issues) = run(&site, |_| {}).await;

    let found = |code: &str| -> Vec<(String, String)> {
        issues
            .iter()
            .filter(|i| i.code == code)
            .map(|i| (i.url.clone(), i.detail.clone()))
            .collect()
    };
    let (x, y, own) = (site.url("/x"), site.url("/y"), site.url("/self"));
    assert_eq!(
        found("redirect-loop"),
        vec![
            (own.clone(), format!("{own} -> {own}")),
            (x.clone(), format!("{x} -> {y} -> {x}")),
        ]
    );
    let (old, mid, home) = (site.url("/old"), site.url("/mid"), site.url("/"));
    assert_eq!(
        found("redirect-chain"),
        vec![(old.clone(), format!("2 hops: {old} -> {mid} -> {home}"))]
    );
    for path in ["/x", "/y", "/self"] {
        assert_eq!(site.hits(path), 1, "{path}");
    }
}

/// The page behind a meta refresh is found, one that only waits is like a link
/// and a loop of them ends.
#[tokio::test]
async fn meta_refreshes_are_followed() {
    let site = serve(|_| {
        let to = |content: &str| format!(r#"<meta http-equiv="refresh" content="{content}">"#);
        HashMap::from([
            (
                "/",
                html("The choice of a language", &to("0; url=/en/"), ""),
            ),
            (
                "/en/",
                html(
                    "The start page in English",
                    "",
                    r#"<a href="/ping">Ping</a> <a href="/self">Self</a> <a href="/live">Live</a>
                       <a href="/moved">Moved</a> <a href="/exit">Exit</a>"#,
                ),
            ),
            (
                "/ping",
                html("The first of the loop", &to("0;URL=pong"), ""),
            ),
            (
                "/pong",
                html("The second of the loop", &to("0;URL='/ping'"), ""),
            ),
            ("/self", html("It reloads at once", &to("0"), "")),
            ("/live", html("The results of the match", &to("60"), "")),
            (
                "/moved",
                html("This page has moved", &to("5; url=/new"), ""),
            ),
            ("/new", html("Where the page is now", "", "")),
            (
                "/exit",
                html(
                    "On the way to another site",
                    &to("0; url=http://localhost:9/"),
                    "",
                ),
            ),
        ])
    })
    .await;
    let (result, issues) = run(&site, |_| {}).await;
    let depth = |path: &str| page(&result, &site.url(path)).depth;
    // At once, it costs no click. After a while, as much as a link.
    assert_eq!((depth("/"), depth("/en/")), (Some(0), Some(0)));
    assert_eq!((depth("/ping"), depth("/pong")), (Some(1), Some(1)));
    assert_eq!((depth("/moved"), depth("/new")), (Some(1), Some(2)));
    assert_eq!(result.pages.len(), 9);
    for path in ["/", "/en/", "/ping", "/pong", "/self", "/live", "/new"] {
        assert_eq!(site.hits(path), 1, "{path}");
    }

    let found: Vec<(&str, String, String)> = issues
        .iter()
        .filter(|issue| issue.code.starts_with("meta-refresh"))
        .map(|issue| (&*issue.code, issue.url.clone(), issue.detail.clone()))
        .collect();
    let url = |path: &str| site.url(path);
    let (ping, pong, own) = (url("/ping"), url("/pong"), url("/self"));
    let outside = "at once to http://localhost:9/".to_string();
    assert_eq!(
        found,
        vec![
            (
                "meta-refresh-loop",
                ping.clone(),
                format!("{ping} -> {pong} -> {ping}")
            ),
            ("meta-refresh-loop", own.clone(), format!("{own} -> {own}")),
            (
                "meta-refresh",
                url("/"),
                format!("at once to {}", url("/en/"))
            ),
            ("meta-refresh", url("/exit"), outside),
            (
                "meta-refresh",
                url("/moved"),
                format!("after 5 s to {}", url("/new"))
            ),
        ]
    );

    // The limits are those of a redirect, or those of a link.
    let (result, _) = run(&site, |cfg| cfg.max_depth = Some(0)).await;
    assert_eq!(result.pages.len(), 2);
    let (result, _) = run(&site, |cfg| {
        cfg.exclude = vec![regex::Regex::new("/new$").unwrap()];
    })
    .await;
    assert!(result.pages.iter().all(|page| !page.url.ends_with("/new")));
}

/// The same page at several addresses, on a server that does not mind them.
#[tokio::test]
async fn copies_of_a_page_are_told_once() {
    let site = serve(|_| {
        let shop = || html("The shop, at any address", "", "<p>Shoes and boots.</p>");
        let clean = || {
            let canonical = r#"<link rel="canonical" href="/contact">"#;
            html("How to get in touch with us", canonical, "<p>Write to us.</p>")
        };
        HashMap::from([
            (
                "/",
                html(
                    "The start page of the shop",
                    "",
                    r#"<a href="/shop">Shop</a> <a href="/shop/">The shop</a> <a href="/Shop">Our shop</a>
                       <a href="/shop?utm_source=home">See the shop</a>
                       <a href="/shop?b=2&amp;a=1">Boots</a> <a href="/shop?a=1&amp;b=2">Shoes</a>
                       <a href="/contact">Contact</a> <a href="/contact?about=shoes">Ask about shoes</a>
                       <a href="/blog/">Blog</a> <a href="/blog">The blog</a>"#,
                ),
            ),
            ("/shop", shop()),
            ("/shop/", shop()),
            ("/Shop", shop()),
            ("/shop?utm_source=home", shop()),
            ("/shop?b=2&a=1", shop()),
            ("/shop?a=1&b=2", shop()),
            ("/contact", clean()),
            ("/contact?about=shoes", clean()),
            ("/blog/", html("The blog of the shop", "", "")),
            ("/blog", Reply::Redirect(301, "/blog/")),
        ])
    })
    .await;
    let (_, issues) = run(&site, |_| {}).await;
    let found: Vec<(&str, String)> = issues
        .iter()
        .filter(|issue| issue.severity == checks::Severity::Warning)
        .map(|issue| (&*issue.code, issue.url.replace(&site.url(""), "")))
        .collect();
    let told = |code: &'static str, path: &str| (code, path.to_string());
    assert_eq!(
        found,
        [
            told("internal-redirect-link", "/blog"),
            told("case-duplicate", "/Shop"),
            told("trailing-slash-duplicate", "/shop/"),
            told("parameter-duplicate", "/shop?a=1&b=2"),
            told("tracked-internal-link", "/shop?utm_source=home"),
        ]
    );
}

#[tokio::test]
async fn limits_are_respected() {
    let site = demo_site().await;

    // Depth 0: the start page only, and no orphan pass (it would mislabel
    // every page the depth limit kept us from).
    let (result, issues) = run(&site, |cfg| cfg.max_depth = Some(0)).await;
    assert_eq!(result.pages.len(), 1);
    assert!(!issues.iter().any(|i| i.code == "orphan-page"));

    let (result, _) = run(&site, |cfg| cfg.max_pages = 3).await;
    assert_eq!(
        result.pages.iter().filter(|p| !p.blocked_by_robots).count(),
        3
    );
    assert!(result.truncated);

    let (result, _) = run(&site, |cfg| {
        cfg.exclude = vec![regex::Regex::new("/(old|missing)$").unwrap()];
    })
    .await;
    assert!(
        result
            .pages
            .iter()
            .all(|p| !p.url.ends_with("/old") && !p.url.ends_with("/missing"))
    );
}

#[tokio::test]
async fn robots_can_be_ignored_and_sitemaps_skipped() {
    let site = demo_site().await;
    let (result, issues) = run(&site, |cfg| {
        cfg.respect_robots = false;
        cfg.use_sitemaps = false;
    })
    .await;
    assert_eq!(page(&result, &site.url("/private/x")).status, Some(200));
    assert_eq!(site.hits("/robots.txt"), 0);
    assert_eq!(site.hits("/sitemap.xml"), 0);
    assert!(result.pages.iter().all(|p| !p.url.ends_with("/orphan")));
    assert!(!issues.iter().any(|i| i.code == "not-in-sitemap"));
}

#[tokio::test]
async fn external_links_are_checked_on_request() {
    // "localhost" and "127.0.0.1" are different hosts to the crawler, so
    // the second server plays the part of another website.
    let other = serve(|_| HashMap::from([("/fine", html("Somebody else's page", "", ""))])).await;
    let fine = format!("http://localhost:{}/fine", other.addr.port());
    let gone = format!("http://localhost:{}/gone", other.addr.port());
    let body = format!(r#"<a href="{fine}">Fine</a> <a href="{gone}">Gone</a>"#);
    let site = serve(move |_| {
        HashMap::from([
            ("/", html("A page with two external links", "", &body)),
            ("/robots.txt", Reply::Body("text/plain", String::new())),
        ])
    })
    .await;

    let (result, issues) = run(&site, |_| {}).await;
    assert_eq!(result.pages.len(), 1);
    assert_eq!(other.hits("/gone"), 0);

    let (result, issues_checked) = run(&site, |cfg| cfg.check_external = true).await;
    assert_eq!(page(&result, &fine).status, Some(200));
    assert!(!page(&result, &fine).internal);
    assert!(
        page(&result, &fine).html.is_none(),
        "external pages are not parsed"
    );
    assert_eq!(page(&result, &gone).status, Some(404));
    assert!(has(&issues_checked, "broken-external-link", &gone));
    assert!(!has(&issues, "broken-external-link", &gone));
    // No sitemap here: said once, against the start URL.
    assert!(has(&issues_checked, "no-sitemap", &site.url("/")));
}

/// A site in several languages, with its annotations in the three places:
/// `/` and `/es` in the HTML, the guides in the `Link` header, and the shop and
/// the blog in the sitemap.
async fn multilingual_site() -> Site {
    serve(|addr| {
        let link = |code: &str, path: &str| {
            format!(r#"<link rel="alternate" hreflang="{code}" href="{path}">"#)
        };
        let entry = |path: &str, versions: &[(&str, &str)]| {
            let versions: String = versions
                .iter()
                .map(|(code, path)| {
                    format!(
                        r#"<xhtml:link rel="alternate" hreflang="{code}" href="http://{addr}{path}"/>"#
                    )
                })
                .collect();
            format!("<url><loc>http://{addr}{path}</loc>{versions}</url>")
        };
        let shop = [("en", "/shop"), ("es", "/tienda"), ("x-default", "/shop")];
        let blog = [("es", "/blog-es"), ("x-default", "/blog-es")];
        HashMap::from([
            (
                "/",
                html(
                    "Home page in English for everybody",
                    &[
                        link("en-UK", "/"),
                        link("es", "/es"),
                        link("de", "/de"),
                        link("fr", "http://localhost:9/fr"),
                        link("x-default", "/"),
                    ]
                    .concat(),
                    r#"<a href="/guide.pdf">Guide</a> <a href="/shop">Shop</a> <a href="/blog">Blog</a>"#,
                ),
            ),
            // Nothing links to it: only the hreflang of the start page.
            (
                "/es",
                html(
                    "Home page in Spanish",
                    &[link("en", "/"), link("es", "/es"), link("ca", "/ca"), link("x-default", "/")]
                        .concat(),
                    r#"<a href="/only-from-es">Not followed</a>"#,
                ),
            ),
            // Named only by the page above, and it does not answer to it.
            ("/ca", html("Home page in Catalan", "", "")),
            (
                "/guide.pdf",
                Reply::Raw(
                    "200 OK\r\nContent-Type: application/pdf\r\n\
                     Link: </guide.pdf>; rel=\"alternate\"; hreflang=\"en\"\r\n\
                     Link: </guia.pdf>; rel=\"alternate\"; hreflang=\"es\", \
                     </guide.pdf>; rel=\"alternate\"; hreflang=\"x-default\""
                        .into(),
                    "not really a pdf".into(),
                ),
            ),
            ("/guia.pdf", Reply::Body("application/pdf", "neither".into())),
            ("/shop", html("The shop in English", "", "")),
            ("/tienda", html("The shop in Spanish", "", "")),
            ("/blog", html("The blog in English", "", "")),
            (
                "/blog-es",
                html("The blog in Spanish", r#"<meta name="robots" content="noindex">"#, ""),
            ),
            (
                "/sitemap.xml",
                Reply::Body(
                    "application/xml",
                    format!(
                        r#"<urlset xmlns:xhtml="http://www.w3.org/1999/xhtml">{}{}{}</urlset>"#,
                        entry("/shop", &shop),
                        entry("/tienda", &shop),
                        entry("/blog", &blog),
                    ),
                ),
            ),
        ])
    })
    .await
}

#[tokio::test]
async fn hreflang_is_read_from_its_three_places() {
    let site = multilingual_site().await;
    let (result, issues) = run(&site, |_| {}).await;

    let read = |path: &str| -> Vec<(HreflangSource, String, String)> {
        page(&result, &site.url(path))
            .hreflang()
            .map(|(source, found)| (source, found.lang.clone(), found.href.clone()))
            .collect()
    };
    let said = |source, code: &str, path: &str| (source, code.to_string(), site.url(path));
    assert_eq!(read("/").len(), 5);
    assert_eq!(read("/")[1], said(HreflangSource::Html, "es", "/es"));
    assert_eq!(
        read("/guide.pdf"),
        [
            said(HreflangSource::Header, "en", "/guide.pdf"),
            said(HreflangSource::Header, "es", "/guia.pdf"),
            said(HreflangSource::Header, "x-default", "/guide.pdf"),
        ]
    );
    assert_eq!(
        read("/tienda"),
        [
            said(HreflangSource::Sitemap, "en", "/shop"),
            said(HreflangSource::Sitemap, "es", "/tienda"),
            said(HreflangSource::Sitemap, "x-default", "/shop"),
        ]
    );

    // The versions that nothing links to are visited, once each, and their
    // links are not followed. The ones on other sites are left alone.
    for path in ["/", "/es", "/ca", "/de", "/guia.pdf", "/tienda", "/blog-es"] {
        assert_eq!(site.hits(path), 1, "{path}");
    }
    assert_eq!(page(&result, &site.url("/ca")).depth, None);
    assert_eq!(site.hits("/only-from-es"), 0);
    assert!(result.pages.iter().all(|page| page.internal));

    let found: Vec<(&str, String, &str)> = issues
        .iter()
        .filter(|issue| issue.code.starts_with("hreflang-"))
        .map(|issue| (&*issue.code, issue.url.clone(), issue.detail.as_str()))
        .collect();
    let (home, es) = (site.url("/"), site.url("/es"));
    let blog = format!("noindex; alternate of 1 page, e.g. {}", site.url("/blog"));
    let gone = format!("404; alternate of 1 page, e.g. {home}");
    let guide = format!(
        "does not name 1 page that names it, e.g. {}",
        site.url("/guide.pdf")
    );
    let ca = format!("does not name 1 page that names it, e.g. {es}");
    assert_eq!(
        found,
        vec![
            ("hreflang-invalid-code", home, "\"en-UK\" (unknown region)"),
            (
                "hreflang-broken-target",
                site.url("/blog-es"),
                blog.as_str()
            ),
            ("hreflang-broken-target", site.url("/de"), gone.as_str()),
            ("hreflang-missing-return", site.url("/ca"), ca.as_str()),
            (
                "hreflang-missing-return",
                site.url("/guia.pdf"),
                guide.as_str()
            ),
            ("hreflang-missing-self", site.url("/blog"), ""),
        ]
    );
    // It is not in the sitemap: it is not an orphan of it.
    assert!(!has(&issues, "orphan-page", &es));
}

/// A crawl that may not reach a version does not guess what is there.
#[tokio::test]
async fn versions_out_of_reach_are_not_judged() {
    let site = multilingual_site().await;
    let about_others = |issues: &[Issue]| -> Vec<String> {
        let codes = ["hreflang-broken-target", "hreflang-missing-return"];
        issues
            .iter()
            .filter(|issue| codes.contains(&&*issue.code))
            .map(|issue| issue.url.clone())
            .collect()
    };
    let (result, issues) = run(&site, |cfg| cfg.max_pages = 1).await;
    assert_eq!(result.pages.len(), 1);
    assert_eq!(about_others(&issues), Vec::<String>::new());

    let (_, issues) = run(&site, |cfg| {
        cfg.exclude = vec![regex::Regex::new("/(de|ca)$").unwrap()];
    })
    .await;
    // Of the versions that no page links to, the ones that are not excluded are
    // read and judged as usual.
    let read = ["/blog-es", "/guia.pdf"].map(|path| site.url(path));
    assert_eq!(about_others(&issues), read);
    assert_eq!(site.hits("/de"), 0);
}

/// The template of a shop with two mistakes, a page that is right and the
/// structured data of a page that is not in search results.
#[tokio::test]
async fn structured_data_is_read_and_checked() {
    let site = serve(|_| {
        let ld = |json: &str| format!(r#"<script type="application/ld+json">{json}</script>"#);
        let trail = |last: &str| {
            ld(&format!(
                r#"{{"@context":"https://schema.org","@type":"BreadcrumbList","itemListElement":[
                {{"@type":"ListItem","position":1,"name":"Shop"}},
                {{"@type":"ListItem","position":2,"name":"{last}"}}]}}"#
            ))
        };
        let product = |name: &str| {
            ld(&format!(
                "\n{{\n  \"@context\": \"https://schema.org\",\n  \"@type\": \"Product\",\n  \
                 \"name\": \"{name}\",\n  \"offers\": {{\"price\": 1}}\n}}\n"
            ))
        };
        let noindex = r#"<meta name="robots" content="noindex">"#;
        HashMap::from([
            (
                "/",
                html(
                    "The start page of the shop",
                    &ld(r#"{"@context":"https://schema.org","@graph":[{"@type":"WebSite","name":"Shop"},
                        {"@type":["Store","Organization"],"name":"Shop","address":{"@type":"PostalAddress"}}]}"#),
                    r#"<a href="/red">Red shoe</a> <a href="/big">Big shoe</a> <a href="/old">Old shoe</a>"#,
                ),
            ),
            (
                "/red",
                html("The page of a red shoe", &(trail("Red") + &product("Red")), ""),
            ),
            (
                "/big",
                html(
                    "The page of a big shoe",
                    &(trail("Big") + &product(r#"The "big" shoe"#)),
                    "",
                ),
            ),
            (
                "/old",
                html(
                    "The page of an old shoe",
                    &(noindex.to_string() + &trail("Old") + &ld("{")),
                    "",
                ),
            ),
        ])
    })
    .await;
    let (result, issues) = run(&site, |_| {}).await;

    let types = |path: &str| {
        let html = page(&result, &site.url(path)).html.as_ref().unwrap();
        (html.json_ld_count, html.json_ld_types.join(" "))
    };
    assert_eq!(
        types("/"),
        (1, "WebSite Store Organization PostalAddress".into())
    );
    assert_eq!(types("/red"), (2, "BreadcrumbList Product ListItem".into()));
    assert_eq!(types("/big"), (2, "BreadcrumbList ListItem".into()));

    let (red, big) = (site.url("/red"), site.url("/big"));
    let found: Vec<(&str, &str, &str)> = issues
        .iter()
        .filter(|issue| issue.code.starts_with("structured-data-"))
        .map(|issue| (&*issue.code, issue.url.as_str(), issue.detail.as_str()))
        .collect();
    let trail = |other: &str| {
        format!("BreadcrumbList without itemListElement.item (also on 1 other page, e.g. {other})")
    };
    assert_eq!(
        found,
        vec![
            (
                "structured-data-unreadable",
                big.as_str(),
                "block 2, line 5, column 17: missing comma, or quotation mark without its \
                 backslash, near \"\": \"Product\", \"name\": \"The \"big\" shoe\", \"offer\""
            ),
            ("structured-data-missing-property", &big, &trail(&red)),
            ("structured-data-missing-property", &red, &trail(&big)),
        ]
    );
}
