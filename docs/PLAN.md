# Crawlroad plan

Written on 2026-12-23. The control session keeps it up to date; the coding and
design sessions read it and do not change it.

## 1. What it is and who it is for

An open source SEO crawler: it walks a website the way a search engine would
and says what needs fixing.

It is meant for people who do technical SEO every day and today pay for a
licence or get by with partial tools: consultants, agencies with many client
sites, and developers who want to watch the SEO of every deployment.

## 2. Where we are

Version 0.1.0 was published on 2026-12-26, with executables for Windows, macOS
and Linux: https://github.com/IvanChesa/crawlroad/releases/tag/v0.1.0. It is
not on crates.io.

- Command line: it crawls, obeys robots.txt, reads sitemaps and records
  redirects hop by hop.
- 68 checks in three levels (errors, warnings, notices).
- Summary on screen and, with `--output`, an HTML report, CSV and JSON.
- `--fail-on` for continuous integration.
- Only a list of URLs or only the sitemaps, own headers, fields taken from every
  page and a `sitemap.xml` made from the crawl.
- Everything there is to read, in English or in Spanish (`--lang es`).
- `crawlroad ui`: the same in an application, in the browser of the computer.
- 392 tests of the program and 69 of the application; CI on Linux, Windows and
  macOS.

What it does not do is in the table in section 6.

Status on 2026-12-27:

- **Phase 2, merged** (pull request 1). The CI builds the five executables,
  tests them once packaged and creates the version on GitHub. Still missing:
  publishing on crates.io (the account and the token are Iván's; the steps are
  in `docs/RELEASING.md`) and the online example report.
- **0.1.0, published** with Iván's approval (pull request 8, tag `v0.1.0`). The
  Windows executable, downloaded from the public page, matches its checksum
  and crawls ivanchesa.com. Only the CI has tested the macOS and Linux ones.
- **Block 1.1, merged** (pull request 2): the mockup accepted by Iván, with the
  Barlow typeface embedded (90.7 KB per report).
- **Block 1.2, merged** (pull request 3): the 38 explanations in English and
  `crawlroad explain`.
- **Redirect loops, fixed** (pull request 4): the ones that no redirect led
  into were not reported as `redirect-loop`.
- **Brand name: Crawlroad**, chosen by Iván on 2026-12-23. **Block 1.5,
  merged** (pull request 6) on 2026-12-26, and the GitHub repository renamed:
  the old address redirects.
- **Block 1.3, merged** (pull request 5): `--output` writes `report.html`, and
  `crawl.json` has the start time, the settings, the command and the data of
  each finding.
- **Block 1.4, merged** (pull request 7) on 2026-12-26: the report, the summary
  and the explanations in Spanish. This completes phase 1. Not tested yet: a
  real screen reader, Firefox and Safari.
- **Documentation in English only**, decided by Iván on 2026-12-26.
- **Block 3.0, merged** (pull request 10) on 2026-12-26: rules and texts split
  by family, and `crawlroad.toml` with limits, rules to turn off and
  exclusions. Without that file, the results are the same as in 0.1.0. How to
  add a rule is in `docs/ADDING-RULES.md`. It is not in any published version
  yet.
- **Block 3.1, merged** (pull request 11) on 2026-12-26: hreflang in the HTML,
  the `Link` header and the sitemaps, with six rules. Not tested on a real
  site that has hreflang.
- **Block 3.4, merged** (pull request 12) on 2026-12-26: five rules about
  internal links and a link score for each page.
- **Block 3.2, merged** (pull request 13) on 2026-12-27: the JSON-LD of each
  page, with two rules. What each type needs comes from Google's documentation
  of that day; not compared with its Rich Results Test. Microdata and RDFa are
  left out.
- **Block 3.3, merged** (pull request 14) on 2026-12-27: CSS, scripts and fonts
  are requested, six rules about them and about the server, and the canonical
  of the `Link` header counts. A crawl makes more requests than before;
  `--no-resources` avoids it.
- **Block 3.6, merged** (pull request 15) on 2026-12-27: six rules about the same
  page at several URLs, links with campaign parameters and `meta refresh`.
- **Block 3.5, merged** (pull request 16) on 2026-12-27: five rules about similar
  pages, thin content, pages that say "not found" with a 200 and answers that
  cannot be read. Each crawl asks for one address that does not exist. The limits
  (90 % of the text, 50 words) have not been tried on a real site with these
  problems.
- **Block 3.7, merged** (pull request 17) on 2026-12-27: `--list`,
  `--sitemap-only`, `--header`, `[extract]` and `--save-sitemap`. Not tried on a
  real private site.
- **Phase 3 is complete, and none of it is in a published version yet.**
- **Block 4.1, merged** (pull request 19) on 2026-12-27: `crawl.json` has a format
  number, says which rules ran and with which limits, and can be read again, the
  files of 0.1.0 included. Two crawls of a site that has not changed give the same
  files. Files are written apart and take their place together. Not tried with a
  disk that is really full.
- **Block 4.3, merged** (pull request 18) on 2026-12-27: the mockup of the change
  report. Iván chose the same day: the road goes ahead, with the verdict at the
  top, and redirects do not count as lost pages.
- **Block 4.2, merged** (pull request 20) on 2026-12-27: `crawlroad diff` and
  `--baseline`, with `changes.html` and `changes.csv`. A `crawl.json` with names
  that Crawlroad never writes is refused, and two crawls in the wrong order are
  told. Not tried on two crawls a week apart of a site that did change, nor with
  Ctrl-C on Windows.
- **Phase 4 is complete, and it is not in a published version yet.**
- **Block 5.1, merged** (pull request 21) on 2026-12-27: the mockup of the
  application, in `design/app/`. Iván chose the same day the strip with one box per
  problem and the rest of what it recommends: see phase 5.
- **Block 5.2, merged** (pull requests 22 and 23) on 2026-12-27: the kept crawls and
  the local server, with its API in `docs/API.md`. `crawlroad ui` is hidden in
  `--help` and opens a provisional page. Attacked from other pages in a browser and
  from another program, and nothing got in. Not tried in Firefox or Safari, by
  another user of the same computer, nor letting it open the browser by itself.
- **Two crawls that end at the same time, fixed** (pull request 24) on 2026-12-27: one
  of them could be lost, and so could one that ended while the last crawl of its site
  was being deleted. The CI of `main` found it on Windows after block 5.2.
- **The same fault on macOS, fixed** (pull request 27) on 2026-12-28: there a folder that
  is being deleted answers with another error. Measured on GitHub's Macs: 621 failures in
  1,051 rounds without the fix, none in 1,081 with it. Not tried with two programs, only
  with two crawls in one.
- **Block 5.3, merged** (pull requests 25 and 26) on 2026-12-28: the application, in
  Angular, in `app/`, embedded already built. `crawlroad ui` is announced. Used in a
  browser against the mockup, with a hostile site, one of 5,921 URLs and the program
  killed in the middle. Not tried in Firefox or Safari, on a real phone, with a screen
  reader, nor opening the folder on macOS and Linux.
- **Next:** 5.4, started on 2026-12-30.
- 0.3 is not published: Iván said on 2026-12-27 to wait.

## 3. The field

Data from GitHub and crates.io on 2026-12-23.

| Tool | What it is | Data |
|---|---|---|
| Screaming Frog SEO Spider | The industry standard. Paid, closed, desktop. Free version limited to 500 URLs. | Its site refuses automated reading; what is said about it here is general knowledge, not checked today. |
| LibreCrawl | Open alternative in Python, with a local web interface. | 1184 stars, active. |
| SiteOne Crawler | Crawler and analyser in Rust (rewritten from PHP). Command line, HTML report, quality gate for CI, offline copy, conversion to Markdown. Aimed at development and operations. | 1061 stars. |
| SEOnaut | Open SEO auditor in Go, as a web application with a server and a database. | 897 stars. |
| `site-audit`, `sitecheck` | Two command line auditors in Rust, from November 2026. | Fewer than 100 downloads each. |

What this means: **"a crawler in Rust with an HTML report" already exists**
(SiteOne). Repeating it adds nothing. Nor does it make sense to compete with
Screaming Frog on number of features from day one.

## 4. The bet

To be the open tool **for the work of an SEO agency**, which is exactly what
the open alternatives cover worst:

1. **SEO depth, not a generalist.** Indexability, canonicals, hreflang,
   structured data, internal linking. SiteOne also looks at security,
   performance and accessibility; here one thing is done, and done well.
2. **Comparing crawls.** What has changed since last week: what broke, what
   was fixed. It is what an agency needs with every client and what the open
   tools solve least.
3. **Reports that can be handed over.** A well designed report, with an
   explanation of each problem and how to fix it, that a client understands.
4. **English and Spanish.** Explanations and reports in both languages. No open
   alternative offers it in Spanish.
5. **A single executable.** No Python, no Java, no server or database to
   install. The graphical interface included.

What it is **not** going to be:

- A copy of Screaming Frog. Same needs, own design and code.
- A tool to get around blocks: no CAPTCHAs, no fake fingerprints, no IP
  rotation.
- A cloud service with accounts.
- An auditor of everything (security, accessibility, in-depth performance).

## 5. Principles

- **It runs on the user's own computer.** The crawl, the data and the reports
  stay there: no server of ours, no accounts and no telemetry. The interface of
  phase 5 also runs locally. It only connects to the site being crawled and, in
  phase 7, to Google if the user turns it on with their own key. Decided by
  Iván on 2026-12-23.
- **Polite by default.** It obeys robots.txt, identifies itself and does not
  overload servers.
- **What you see is what there is.** Every figure in the report can be checked
  by hand; no magic scores.
- **Every problem says what to do.** A rule without an explanation and a fix is
  not finished.
- **Stable formats.** Rule codes, CSV columns and exit codes are a public
  interface: they change with notice.
- **Design with an idea of its own.** No generic template.
- **It builds without a C compiler.** Pure Rust dependencies whenever possible.

## 6. Phases

| Phase | Version | What it adds | Sessions | Depends on |
|---|---|---|---|---|
| 0. Core | 0.1 | Crawl, 38 checks, CSV and JSON | done | — |
| 1. Report | 0.2 | HTML report to hand over, explanations, Spanish | done | 0 |
| 2. Installable | 0.2.x | Downloadable executables, crates.io, online example report | done, except crates.io and the example report | 0 (in parallel with 1) |
| 3. SEO depth | 0.3 | hreflang, structured data, resources, linking, duplicates, crawl modes | 8 coding | 1 |
| 4. Compare | 0.4 | Save crawls and see what has changed | 2 coding, 1 design | 3.0 |
| 5. Interface | 0.5 | Local application in the browser, inside the executable | 2 design, 4 coding | 4 |
| 6. JavaScript | 0.6 | Crawl sites rendered with JavaScript | 2 coding | 3.0 |
| 7. Google data | 0.7 | PageSpeed, Search Console | 2 coding | 3.0 |
| 8. Large sites | 0.8 | A million URLs without running out of memory | 2 coding | 4 |
| 1.0 | 1.0 | Frozen formats and complete documentation | 1 | all |

Phases 6, 7 and 8 do not depend on each other: their order is decided when we
get there, by what users ask for.

The contents of phases 1 and 2 that are done went out in 0.1.0.

### Phase 1. Report (0.2)

Goal: `--output` leaves a `report.html` that can be sent to a client as it is.

- **1.1 Design.** Mockup with real data (the crawl of ivanchesa.com and a test
  site with problems). Iván chooses before any coding. Starting point, already
  worked out in the control session:
  - Centrepiece: a "depth map" of the site. One cell per URL, in rows by clicks
    from the start page; healthy pages stay in the background and problems
    stand out.
  - Below it: what to fix (by severity), all the URLs (a table with search,
    filters and sorting) and how the crawl was done.
  - Colours already checked with the validator of the `dataviz` skill on the
    light background `#f2f4f3`: blue `#257de0` (healthy), amber `#f2a600`
    (redirect) and red `#dc3c3d` (broken) pass every test, as long as amber
    has a shape or a label besides the colour. A teal `#1f6f66` for the healthy
    ones does **not** work: with protanopia it is confused with the red. Dark
    mode is not validated.
  - A single file, with no external resources, that works offline.

  Delivered on 2026-12-23 in `design/report/` (pull request 2): the report as a
  rally road book, with the depth map as the centrepiece. Its `README.md` has
  the decisions, the accessibility review and which part of `mockup.html` is
  the report and which is there to help review it. Accepted by Iván on
  2026-12-23, with these decisions: the typeface is embedded (a family with an
  open licence, chosen in the mockup), the map keeps its second reading ("what
  needs fixing") and healthy pages are solid blue, not in the background.
- **1.2 Explanations.** For each rule: what it means, why it matters and how to
  fix it. They live in the code as data; the report and a
  `crawlroad explain <rule>` command use them.
- **1.3 Coding the report.** Following the chosen mockup. It must run smoothly
  with 10,000 URLs. What the mockup brought to light and this block has to
  solve:
  - `crawl.json` does not save the start time, the settings or the command, and
    the report shows them. Adding them extends a public format: it is noted in
    `CHANGELOG.md`. Phase 4 needs them too.
  - The `detail` of each finding is an English sentence with URLs in it. It
    needs structure, to link the URLs without guessing them and so that block
    1.4 can say it in Spanish.
  - `design/` must not go into the crates.io package: add it to `exclude` in
    `Cargo.toml`.
  - `http-page` fires on every page of a site on `localhost`. Decided: the rule
    stays silent on `localhost`, `*.localhost`, `127.0.0.0/8` and `::1`, where
    not using HTTPS is normal.
  - The fonts travel inside the program: their licence (OFL) has to be in the
    package and in the files of each version, and the `license` field in
    `Cargo.toml` has to say so.
  - The texts of a crawled site are someone else's data: none of them may run
    code or break the report.
  - The report is handed to clients: the command and the settings it shows
    cannot contain passwords or paths of the computer that generates it.
- **1.4 Spanish.** `--lang es`: explanations and report in Spanish. What the
  previous blocks brought to light:
  - What is there to be read changes language: `report.html`, the summary on
    screen and `explain`. The CSV files, `crawl.json`, `--help` and the errors
    stay in English, because the data is a public interface.
  - The titles of the rules are only in English, in `RULES`. The Spanish ones
    go with the explanations, in their table by language, and a test checks
    that none is missing.
  - The sentences of each finding come from `src/detail.rs`, not from
    translating the English sentence.
  - In the sheet of a URL, the steps of a redirect are aligned to the right,
    and a URL that is only reached through a redirect says "Linked from 0
    pages". Both are fixed here.
  - `docs/report.png` goes back to the test site: the screenshot of
    ivanchesa.com, with no errors or warnings, shows little.
- **1.5 New name: Crawlroad.** It goes before 1.4 and with no other session
  running, because it touches almost every file. The `crawlroad` command and
  package, the library, the User-Agent, the report, the executables, the CI,
  both README files and the rest of the documentation. Where the program is
  introduced, "SEO crawler" stays as its description, so that people can find
  it. The control session renames the GitHub repository when merging. The rule
  codes and the CSV columns do not change.

Done when: the report of a real site with problems can be understood without
opening the CSV files, works with the keyboard, on a phone and in dark mode,
and passes an accessibility review.

### Phase 2. Installable (0.2.x)

Goal: someone without Rust can use it in two minutes.

- Executables for Windows, macOS and Linux on GitHub Releases, built by the CI
  when a version is tagged.
- Publishing on crates.io (`cargo install crawlroad`). The account and the
  token are Iván's.
- `CHANGELOG.md`, a contributing guide and issue templates.
- An example report published on GitHub Pages, linked from the README.

Done when: on a clean Windows it can be downloaded and run, and it produces a
report without installing anything else.

### Phase 3. SEO depth (0.3)

Goal: cover what a technical SEO expects to find.

- **3.0 Get the code ready to grow.** One rule per file or per family, so that
  several sessions do not collide. Configuration file (`crawlroad.toml`):
  thresholds, enabled rules, exclusions. It goes first and alone.
- **3.1 hreflang.** Valid codes, return links, `x-default`, consistency with
  the canonical; also in sitemaps and headers.
- **3.2 Structured data.** Read JSON-LD, detect types, required properties of
  the usual types.
- **3.3 Resources and headers.** Broken CSS, scripts and fonts; image weight;
  compression and caching; HSTS. The canonical sent in the HTTP header, which
  `missing-canonical` does not see today.
- **3.4 Internal linking.** Link text, pages with few incoming links, internal
  link score, pagination.
- **3.5 Content.** Near duplicates, thin content, 404 errors that answer 200.
  `missing-h1` should take into account the `alt` of an image inside the
  `<h1>`. `duplicate-title` and `duplicate-description` should not fire
  between the pages of one list: Google says that they can share them.
  `urls::split_page_number` tells which ones they are. A page whose answer
  cannot be read (bad or unknown compression, a connection that breaks) gets
  `missing-title` and `missing-h1`, which is not true: it should say that the
  answer cannot be read, and nothing about its content.
- **3.6 URLs and redirects.** Upper case, parameters, inconsistent trailing
  slashes, `meta refresh`. `internal-redirect-link` should not fire on the URLs
  of a loop: its explanation says that the links work.
- **3.7 Crawl modes.** List of URLs, sitemap only, custom extraction (CSS
  selectors and regular expressions), own headers and cookies, generating a
  `sitemap.xml`. With any `--exclude`, the crawl does not look for pages that
  are only in the sitemap or in hreflang, so `orphan-page` never fires: with
  `crawlroad.toml` that can become permanent for a site.

Left for after phase 3, noticed on the way:

- No rule warns when robots.txt blocks a style sheet or a script that the pages
  need. The crawl records it, but nothing says it.
- `duplicate-content` fires between the versions of a page that hreflang joins,
  and between pages of one list, when their text is exactly the same.
- A page with tens of thousands of nested elements takes many seconds to read,
  and there is no limit for that.
- With `--no-sitemap`, the report and `pages.csv` say that a URL is not in the
  sitemap, when nobody looked. With `--no-resources`, or without
  `--check-external`, the rules that could not run count as checks that found
  nothing. Since 4.1, `rules.not_run` in `crawl.json` has them; the report does
  not use it yet.
- A crawl without `[extract]` leaves the `extracted.csv` of an earlier one in the
  folder, and one without `--baseline` leaves the `changes` files.

3.1 to 3.7 can go in parallel once 3.0 is done.

Done when: every new rule has a test, an explanation in both languages and
appears in the report.

### Phase 4. Compare (0.4)

Goal: answer "what has changed?".

- **4.1 Save.** A crawl that can be read again by a later version. The starting
  point is `crawl.json`, which people already have: a number for its format, a
  stable order in it and in the CSV files, and what is needed to know whether
  two crawls can be compared (settings, limits, which rules ran, whether it was
  cut). Another format, or storage in pure Rust, only if a large crawl shows
  that `crawl.json` is not enough. The files that 0.1.0 wrote are read, or
  refused with a clear message.
- **4.2 Compare.** `crawlroad diff previous current`: new and solved problems,
  changes of status, title, canonical and indexability. `--baseline` so that
  the CI fails only on new problems. The description of pull request 19 has the
  types to read a crawl, what makes two findings the same one, and when two crawls
  cannot be compared.
  - The baseline is read before anything is written, so `--baseline` can be the
    same folder as `--output`: compare with the last crawl, and take its place.
    No history of crawls is kept.
  - With `--baseline`, `--fail-on` looks only at the new problems. The ones that
    cannot be compared are told and do not fail.
  - The result is told on screen, in a report like the mockup of 4.3 (in both
    languages, one file, offline) and in a CSV file.
- **4.3 Design of the change report.** Of the same family as the crawl report,
  not a new identity. A mockup with real data first; Iván chooses. It has to
  tell what changed in the site from what changed in the way of looking at it
  (other settings, a newer version with more rules, a crawl that was cut), and
  "nothing has changed" is a result too.

4.1 and 4.3 go in parallel. 4.2 needs 4.1, and shows its results as 4.3 says.

Done when: two crawls of the same site a week apart give a change report that
can be sent.

Left for after phase 4, noticed on the way:

- When one of the crawls was cut, a problem that depends on who links to a URL is
  never called new, even if the crawl that was cut is the one that found it. It is
  on the cautious side.
- After moving a site to `https` or to `www.`, every URL counts as gone and new:
  the change report of that week says "worse".
- When a crawl stops at its limit, the report still says that it followed every
  link.
- With `--lang en`, a connection that fails has the message of the operating
  system in the language of the system.
- A crawl is written only when it ends: closing the program loses it. Phase 8 has
  going on from there.

Left for after block 5.2, noticed on the way:

- In English, `description-too-short` says "1 characters".
- `trash`, which moves a crawl to the Recycle Bin, is not maintained since this
  month. It is behind one function (`src/kept/bin.rs`), to be changed when there is
  a good successor.
- `chrono` may be flagged as unmaintained too: to check in the advisory database.
- In the CSV files, a cell that comes from the site can start with `=`, and a
  spreadsheet takes it for a formula. So since 0.1.0.
- Another program of the same computer that opens 200 connections and says nothing
  makes the application wait up to 10 seconds.

### Phase 5. Interface (0.5)

Goal: use it without a terminal. `crawlroad ui` opens the application in the
browser; everything is still a single executable.

- **5.1 Design.** Identity and screens: new crawl, live progress, problems, URL
  table, sheet of a URL, comparison, history. A mockup that can be used, with
  data of real crawls; Iván chooses.
  - Of the same family as the two reports. They stay as they are: they are what is
    sent to a client. The application is where one works, and it opens them.
  - It has to be clear without knowing the command line, and to say what only an
    application can: what is happening now, and what to do next.
  - **Chosen by Iván on 2026-12-27:** the strip of problems, with the map in its
    first box. Crawls are kept in `Crawlroad` in the user's folder, by site and
    date; nothing is deleted on its own, and what is deleted goes to the Recycle
    Bin. In sight, only the address and a sentence with what will be done. What has
    been looked at is remembered, in a small file beside the crawl.
  - To correct when it is programmed: the strip counts problems (16 errors) and the
    verdict counts URLs (13 with errors). Together they look like a mistake.
- **5.2 Local server.** What `design/app/README.md` says that each screen needs:
  the kept crawls, starting and stopping one, the live stream, the data of a crawl
  and of a comparison, the reports and the CSV files, and what has been looked at.
  - It only listens on the computer itself, and that is not enough: another page
    open in the same browser must not be able to read it nor to order anything.
  - The API is written down, because 5.3 is programmed against it.
  - `crawlroad ui` is not announced until there is an application to open.
- **5.3 Application. Merged.** Angular, because Iván knows it well and will be able to
  maintain it. The CI builds it and it is embedded in the executable.
  - The mockup is the contract of what is seen, and `docs/API.md` of what is asked for.
  - Left out: changing the folder from the page. It would take a path from the page, and
    there is no check of one worth trusting. `--folder` does it.
  - Repeating a crawl of a list asks for the list again. The mockup says that the user
    agent goes in `crawlroad.toml`, and it does not: it is an option of the crawl.
  - Whoever has Rust and not Node can still build the program.
- **5.4 Packaging and end-to-end tests.** Two pull requests, in this order.
  - **Tests in a browser.** The real program, with a local site made for it, used as a
    person does: the first crawl, watching it, a problem and its sheet, marking it as
    looked at, crawling again after a fix, what has changed, the table, handing over
    (the files are downloaded and opened), the kept crawls, deleting one, settings,
    both languages, stopping, and the program closed in the middle.
    - Recommendation: Playwright, only for development. In the CI, with its Chromium,
      Firefox and WebKit, which is the engine of Safari; on the computer of whoever
      programs, with the Chrome that is already there, without downloading browsers.
    - Also at 375 px, with the keyboard only, and with an automatic check of
      accessibility in every screen, light and dark.
    - No fixed waits. A test that fails now and then is a fault, of the test or of the
      program: it is found, and not tried again until it passes.
    - Never the real `~/Crawlroad`, nor anything left in the Recycle Bin.
    - They are a job of the CI, of ten minutes at most.
  - **What people download.** Whoever does not use a terminal has to be able to open the
    application from the unpacked folder with a double click, on Windows, macOS and
    Linux, and today they cannot. Recommendation: a small file next to the program that
    runs `crawlroad ui`, and not a change in what the program does without arguments.
    - The release job opens the application from every package it makes, on its own
      system, and crawls a local site through it.
    - Neither the program nor that file are signed: Windows and macOS warn about them.
      The README says what is seen and what to do, without telling anybody to turn a
      protection off for the whole computer.
    - Opening the folder of the crawls has not been tried on macOS nor on Linux.
    - No installers, no signing and no package managers: they cost money or accounts,
      and are Iván's to decide. No version is published.
- **5.5 The name of the agency on the reports.** Name and logo of whoever sends
  them. It changes the two reports and not the application. A mockup first.

Done when: someone who does not use the terminal starts a crawl, watches it
progress, finds the problems and exports the report.

### Phase 6. JavaScript (0.6)

Optional crawl with a Chrome already installed on the computer. Comparison
between the HTML the server sends and the one left after running the scripts.

### Phase 7. Google data (0.7)

PageSpeed and real user data per URL; Search Console (clicks, impressions, URLs
that Google knows and the crawl does not find, and the other way round). The
keys are provided by the user and are never saved in the repository.

### Phase 8. Large sites (0.8)

Queue and results on disk, resuming an interrupted crawl, bounded memory.
Published, reproducible measurements.

### How it maps to Screaming Frog

From general knowledge, not checked today on its site.

| Feature | Here |
|---|---|
| Broken links, redirects, titles, descriptions, canonicals, robots, sitemaps | done (0.1) |
| Reports and exports | done (CSV, JSON and HTML) |
| hreflang, internal link score, structured data, CSS and scripts | done (0.3, not published yet) |
| Near duplicates | done (0.3, not published yet) |
| Custom extraction and search, list mode, generating a sitemap | done (0.3, not published yet) |
| Comparing crawls | phase 4 |
| Graphical interface and visualisations | phases 1 and 5 |
| JavaScript rendering | phase 6 |
| PageSpeed, Search Console, Analytics | phase 7 |
| Very large crawls saved on disk | phase 8 |
| Spelling, server log analysis, scheduled crawls | outside the plan for now |

## 7. How we work

- **Control session** (the one that writes this plan): strategy, briefs, review
  and coordination. It does not code or design.
- **A new session per block.** The brief only names the block ("phase 3, block
  3.1"); the rules are in `CLAUDE.md` and the scope is here.
- **Language.** Everything in the repository is in English: code, comments,
  documentation, commits and pull requests. The only Spanish is what the
  program shows with `--lang es`, and the sample data of the tests. Decided by
  Iván on 2026-12-26.
- **Models.** Coding and design: Opus 5.6. Review: medium effort. Fable only if
  Iván asks for it for a block.
- **Branches.** Each block on its own branch (`phase-3-hreflang`) and with its
  own pull request. Nobody writes to `main` directly.
- **Review.** The control session reads the change, checks the CI and tries it
  against the local test site and against ivanchesa.com before proposing the
  merge.
- **Publishing needs Iván's approval**: merging into `main`, tagging a version,
  publishing on crates.io.
- **Design.** Mockup first, Iván chooses, then it is coded. With the design,
  accessibility and data visualisation skills; the report of each session says
  which ones it used.
- **Tests against real sites.** Only our own. Never heavy crawls against other
  people's sites.

## 8. Risks and open decisions

- **Competition.** SiteOne already holds "Rust + HTML report". If phase 4
  (comparing) and Spanish do not turn out to be a real reason to choose this
  tool, the bet has to be reconsidered before phase 5, which is the most
  expensive one.
- **Size.** It is about 30 sessions. Phases 1 to 4 already make a complete and
  distinct tool; from 5 on, usage data decides.
- **Angular for the interface.** It adds Node to the build. The alternative is
  a lighter interface without a framework. To be decided at the start of
  phase 5.
- **This file is public**, because it is in the repository. It contains nothing
  personal.
- **Name.** On 2026-12-23 `crawlroad` was free on crates.io, npm, GitHub,
  `.com` and `.dev`; it is not reserved until it is published (phase 2). The
  trademark registers (EUIPO, OEPM) have not been checked.

## 9. How to know if it is going well

- Phase 1: Iván would use the report with a real client.
- Phase 2: installations from Releases and crates.io; first issues from people
  outside the project.
- Phase 4: the change report is used every week on at least one site.
- In general: stars and issues from third parties as a signal, not as a goal.
