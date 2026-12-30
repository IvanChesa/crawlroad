# Changelog

Notable changes to Crawlroad, newest first. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Rule codes, CSV columns, the structure of `crawl.json` and the exit codes are
a public interface: any change to them is listed here.

## [Unreleased]

### Added

- `crawlroad.toml`, a settings file for a site: the limits of the rules
  (`title_max`, `slow_ms`…), rules to turn off and URLs to leave out. It is
  read from the current folder or from where `--config` says. The command line
  goes on top of it, and anything in it that is not understood is an error with
  exit status 2.
- When a settings file is used, the summary and the report say so, and
  `crawl.json` has these new fields, which are left out when they have nothing
  to say: `crawl.settings.config_file`, `crawl.settings.limits` (the changed
  ones), `crawl.settings.disabled_rules` and `crawl.config`, what
  `crawlroad.toml` has to say for `crawl.command` to repeat the crawl. Without
  a settings file, every file is as it was.
- hreflang: the versions of a page in other languages are read from the HTML,
  from the `Link` header and from the sitemaps, and there are six new rules
  about them: `hreflang-invalid-code`, `hreflang-broken-target`,
  `hreflang-missing-return` and `hreflang-canonicalised` (errors),
  `hreflang-missing-self` (warning) and `hreflang-missing-x-default` (notice).
  A site without hreflang gets the same results as before.
- The versions of the same site that only hreflang names are fetched at the end
  of the crawl, like the URLs that are only in the sitemap. A site that has them
  gets more URLs than before.
- `crawl.json` has two new fields in each page, which are left out when they
  have nothing to say: `hreflang_header` and `hreflang_sitemap`, lists of `lang`
  and `href` like the `html.hreflang` that was already there. `hreflang_count`,
  in `pages.csv`, still counts only the ones in the HTML.
- In the report, the sheet of a URL lists its versions, what each one answered
  and where it is named, and the pages that name it.
- Internal linking, five new rules:
  - `link-without-text` (warning): links with no text, `alt`, `aria-label` or
    `title`.
  - `paginated-canonical` (warning): the second page of a list, or a later one,
    has its canonical on the first. `canonicalised` is no longer reported on
    those pages, unless this rule is turned off.
  - `generic-link-text` (notice): "click here", "read more", "leer más"…
  - `few-inlinks` (notice): an indexable page that few others link to. Its limits
    are `inlinks_min` and `inlinks_site_min`.
  - `only-nofollow-links` (notice): an indexable page with no other links.
- Link score of each page: how much the links of the site point to it, worked out
  with the links of the crawl. The README says how, and how to check it.
- New columns, after the ones there were: `link_score` in `pages.csv`, and
  `other_texts` and `counts_for_score` in `links.csv`.
- New fields in `crawl.json`: `link_score` in each page and, in the links that have
  something to say there, `other_texts` (what else the page calls the URL: the
  `alt`, `aria-label` or `title` of the link and the texts of its other links to
  it) and `also_followed` (the link is `nofollow`, but the page has another to the
  same URL that is not).
- The style sheets, scripts and fonts that the pages load are requested, once
  each, at the end of the crawl. `--no-resources` turns it off. **A crawl has more
  URLs and makes more requests than before**: they are rows in `pages.csv` and
  `crawl.json`, count towards `--max-pages` and, with `--check-external`, include
  the ones on other sites.
- Six new rules about what pages load and how the server sends it. The first two
  are told once for each file, and the rest once for each server:
  - `broken-resource` (error): a style sheet, script or font that fails, or that
    comes as a web page. `broken-page`, `fetch-error` and `broken-external-link`
    are still only for what is linked or shown as an image.
  - `heavy-image` (warning): its limit is `image_kb`.
  - `no-compression` (warning): HTML, CSS or scripts. Its limit is
    `uncompressed_kb`.
  - `short-cache` (notice): CSS or scripts. Its limit is `cache_days`.
  - `no-store-page` (notice): indexable pages with `Cache-Control: no-store`.
  - `missing-hsts` (notice): a site with HTTPS and without
    `Strict-Transport-Security`.
- New columns in `pages.csv`, after the ones there were: `canonical_header`,
  `content_encoding`, `cache_control`, and `loaded_as` and `loaded_by` (what a
  file is for the pages that load it, and how many they are).
- New fields in `crawl.json`. In each page, left out when they have nothing to say:
  `canonical_header`, `content_encoding`, `transferred_bytes`, `cache_control`,
  `cached_for_secs` and `loaded`. In `crawl`, `hsts`, the header of each host that
  sends it. In `crawl.settings`, `check_resources`.
- In the report, the sheet of a URL has its compression, its `Cache-Control`, the
  canonical of its HTTP header and, for a style sheet, a script or a font, how many
  pages load it.
- Structured data: the JSON-LD of each page is read, and there are two new rules
  about it. Microdata and RDFa are not read.
  - `structured-data-unreadable` (error): a block that is not valid JSON, with the
    line and the column where it fails.
  - `structured-data-missing-property` (warning): something that lacks a property
    that Google requires to show it as a rich result. The README has the types and
    the properties. Types that are not in that list are not judged.

  A site without JSON-LD gets the same results as before.
- `crawl.json` has three new fields in the `html` of each page, which are left out
  when they have nothing to say: `json_ld_types` (every type in the JSON-LD, once),
  `json_ld_invalid` (the blocks that cannot be read: `block`, `line`, `column`,
  `problem` and `near`) and `json_ld_unchecked` (how many are too large or too deep
  to be checked).
- In the report, the sheet of a URL lists the types of its structured data.
- Content, five new rules:
  - `unreadable-answer` (error): a page that answers 200 and cannot be read, because
    of its compression or because the connection breaks half-way.
  - `near-duplicate-content` (warning): an indexable page with almost the same text as
    another. Its limit is `near_duplicate_percent`.
  - `soft-404` (warning): a page that says "not found" and answers 200.
  - `no-404-status` (warning): an address that does not exist gets a page, or a
    redirect to one, instead of a 404.
  - `thin-content` (notice): an indexable page with little text of its own. Its limit
    is `words_min`.
- **A crawl makes one more request than before**, to an address that does not exist, to
  see what the site answers. The README says which one and how to do without it. It is
  not in `pages.csv` nor in `pages`: `crawl.json` has it in the new field
  `crawl.missing_page`, with the same shape as a page, and left out when it was not
  asked for.
- URLs, four new warnings about the same page at several addresses. Each one is told
  once for each host:
  - `case-duplicate`: the URLs only differ in upper and lower case.
  - `trailing-slash-duplicate`: with and without a slash at the end.
  - `parameter-duplicate`: with their parameters in another order, or with some that
    do not change the page.
  - `tracked-internal-link`: links of the site to itself with campaign parameters,
    such as `utm_source`.
- `meta refresh`, two new rules: `meta-refresh-loop` (error) and `meta-refresh`
  (warning), for the pages that send people to another URL.
- The page behind a `meta refresh` is crawled: like the target of a redirect if it
  does not wait, and like that of a link if it does.
- `meta_refresh`, a new column at the end of `pages.csv` and a new field in the `html`
  of each page of `crawl.json` (`seconds` and `url`), left out when there is none. In
  the report, it is in the sheet of the URL.
- `--list FILE` crawls only the URLs of a text file, or of the standard input with
  `-`, and `--sitemap-only`, only the ones in the sitemaps. Neither follows links, so
  the rules that need the whole site do not run: the README says which. The map of
  the report has one row then, instead of one for each number of clicks, and
  `depth`, `link_score` and `counts_for_score` are empty.
- `--header` adds headers to the requests, such as the cookie of a staging site,
  from the command line or from a file. They are sent only to the origin of the
  start URL, and only their names are saved.
- `[extract]`, in `crawlroad.toml`: fields to take from every page with a CSS
  selector or a regular expression. They are in a new file, `extracted.csv`, which
  is only written when there are fields, and in the report.
- `--save-sitemap FILE` writes a sitemap with the pages of the crawl that can be
  indexed.
- New fields in `crawl.json`, left out when they have nothing to say: `extracted`
  in each page and, in `crawl.settings`, `mode` (`list` or `sitemap`), `list_urls`,
  `headers` (names) and `extract`.
- `crawl.json` can be read again, to compare a crawl with a later one. It has these new
  fields, and the README says how to use them:
  - `format`, the number of the format, which is 1, and what makes it go up.
  - `rules`: the ones that did their work, each with its revision (`run`), the ones that
    did not (`not_run`) and the value of every limit (`limits`).
  - `about`, in the issues that are told once although they are on many URLs: what they
    are about, which stays the same when the URL they are told on changes. Left out in
    the others.
- In the library, `saved::read` reads a `crawl.json`, those of 0.1.0 included. It refuses,
  saying why, what is not a crawl, is cut or damaged, or has a later format.
- `crawlroad diff PREVIOUS CURRENT` compares two crawls of a site: the pages that can no
  longer be indexed and the ones that can now, the problems that are new, solved or gone
  with their page, and what changed on each URL. Something is new, solved or gone only if
  both crawls could have seen it. Otherwise it is told apart, with the reason. The files of
  0.1.0 can be compared. If the first crawl is the later one, it says so. It has
  `--output`, `--lang` and `--fail-on`.
- `--baseline FILE_OR_DIR`, in a crawl, compares it with an earlier one when it ends. It can
  be the one in the folder of `--output`. With it, `--fail-on` only looks at new problems.
- Two new files in the folder of `--output`, written by `crawlroad diff` and with
  `--baseline`: `changes.html`, a report of what has changed, and `changes.csv`, with the
  columns `change`, `url`, `field`, `previous`, `current`, `severity`, `code`, `detail` and
  `not_compared_because`.
- In the library, `diff::compare` compares two crawls that have been read with
  `saved::read`, or a crawl that has just been made.
- `crawlroad diff` and `--baseline` also read a `crawl.json` compressed with gzip, and a
  folder that has `crawl.json.gz` and no `crawl.json`.
- In the library, and only for what comes later: `kept`, a folder with the crawls that are
  kept, by site and date, each one with its notes. Only `crawlroad ui` uses it.
- `crawlroad ui`, an application in the browser of the same computer, in English and
  Spanish: start a crawl, watch it go, look at the problems one by one, search all the
  URLs, compare two crawls and save the report and the data. The crawls are kept in the
  folder `Crawlroad` of the user, or in the one of `--folder`. It only listens to the
  computer that it runs on. Its interface is in `docs/API.md`. Building the program needs
  Rust 1.89, and nothing else: the application is in the repository already built.
- The downloads open the application with a double click, without a terminal: next to
  the program there is an `Open Crawlroad.cmd` (Windows), `.command` (macOS) or `.sh`
  (Linux). Closing the window that it opens closes the program, and keeps the crawl
  that was running.

### Changed

- Two crawls of a site that has not changed give the same files, except for the times
  and dates. The pages and the links are in the order in which they were asked for;
  before, it was the order in which the answers arrived. That order also decided which
  pages `--max-pages` left out and which one was given as an example.
- The files of `--output` and of `--save-sitemap` are written apart, in files that end in
  `.part`, and take their place when all of them are ready. If the program is stopped or
  the disk fills up, the ones there were stay as they were.
- A page with a `meta refresh` that sends to another URL without waiting is no longer
  indexable: `not_indexable_because` says `meta refresh`. The rules about what a page
  says (title, headings, canonical…) leave it out.
- `duplicate-title`, `duplicate-description` and `duplicate-content` leave out the URLs
  that `case-duplicate`, `trailing-slash-duplicate` or `parameter-duplicate` tell about,
  unless that rule is turned off.
- With `--exclude`, or `exclude` in the settings file, the URLs that are only in the
  sitemap or in hreflang are now requested at the end like in any other crawl,
  except the excluded ones. Those crawls have more URLs, and can have `orphan-page`
  issues that they did not have. Their detail, and their `data` in `crawl.json`
  (`excluded_urls` and `example`), say how many excluded URLs may have the link that
  is missing.
- `--help` groups the options.
- The canonical in the `Link` header counts, when the HTML has none, for every
  rule about canonicals and for `indexable`. A page that only had it there no longer
  gets `missing-canonical`, and a page or a PDF whose header names another URL is
  now `canonicalised` and not indexable. `multiple-canonicals` is also reported when
  the HTML and the header do not agree. The `canonical` column is still that of the
  HTML.
- Requests say `Accept-Encoding: gzip, br, deflate`, and `Accept: */*` for style
  sheets, scripts and fonts. `size_bytes` is still the size without compression; it
  is empty for a compressed file that was not read.

- A page that cannot be read (see `unreadable-answer`) is not indexable, for the new
  reason `unreadable answer`, and no other rule looks at its content. Before, it got
  `missing-title`, `missing-h1` and others that were not true. If nothing of it could
  be read, its `html` is `null` in `crawl.json` and its columns are empty in
  `pages.csv`.
- `duplicate-title` and `duplicate-description` are not reported between the pages of
  one list (`/blog`, `/blog?page=2`…).
- An `<h1>` with only an image has its `alt` as its text, in `missing-h1`,
  `multiple-h1`, the `h1` column and `crawl.json`.

### Fixed

- `internal-redirect-link` is no longer reported on the URLs of a loop, nor on the ones
  that lead into it: it says that the links work, and those do not.
- The text of a link no longer includes the code inside it, such as the
  `<style>` of an SVG or the contents of a `<noscript>`. When its first image has
  an empty `alt`, the `alt` of the next one is used.
- The report no longer says that a problem is on most of the pages when it is on
  URLs that are not pages, such as broken links, files or redirects.

## [0.1.0] - 2026-12-26

First version. Crawlroad runs on your own computer: no server, no account and
no telemetry.

### Added

- Crawl of a whole site from its start URL: internal links, redirects recorded
  hop by hop, sitemaps (indexes and gzipped files included) and click depth.
- robots.txt is obeyed by default, `Crawl-delay` included. The name it obeys
  there, and the one in the User-Agent, is `crawlroad`.
- 38 checks in three levels: errors, warnings and notices.
- `crawlroad explain <RULE>`: what a rule means, why it matters and how to
  fix it. Without a rule, it lists them all.
- Summary on screen and, with `--output`, these files:
  - `report.html`: the whole crawl as a page to read and to hand over. It is
    one file that opens offline and loads nothing. It has a map of the site by
    clicks from the start page, what to fix and how, a table of all the URLs
    with a sheet for each one, and how the crawl was done.
  - `pages.csv`, `links.csv` and `issues.csv`, for a spreadsheet.
  - `crawl.json`, for other programs: the same data, the settings of the crawl
    and a command that repeats it.
- `--lang es`: the summary, the report and `crawlroad explain` in Spanish.
  English is the default. `crawl.json` and the CSV files are the same in both
  languages; `--help` and the error messages are in English.
- `--check-external` to test the links to other sites.
- `--fail-on` to make a CI job fail when there are issues.
- The user name and password of a start URL such as
  `https://user:password@example.com` are sent only to that site. They do not
  appear on screen nor in any file.
- Executables for Windows, macOS and Linux, with their SHA-256 sums.

The code is under the MIT licence. The program carries the Barlow typefaces
for the report, under the SIL Open Font License 1.1.

[Unreleased]: https://github.com/IvanChesa/crawlroad/compare/v0.1.0...main
[0.1.0]: https://github.com/IvanChesa/crawlroad/releases/tag/v0.1.0
