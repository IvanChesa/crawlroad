# Crawlroad

Crawlroad is an SEO crawler, written in Rust. It works on the command line, and
[in your browser](#in-the-browser-crawlroad-ui) if you prefer not to use a terminal.

Point it at a website and it walks every internal link, the way a search
engine would, and tells you what is broken: dead links, redirect chains,
missing or duplicated titles, pages that are in the sitemap but should not
be, pages that should be and are not.

```
$ crawlroad https://example.com

Crawlroad 0.1.0  https://example.com/

  URLs crawled        312 in 9.4 s
  HTML pages          287 (251 indexable)
  Redirects (3xx)     14
  Client errors (4xx) 3
  Server errors (5xx) 0
  Failed requests     0
  Blocked by robots   2
  robots.txt          200
  Sitemap             1 file, 260 URLs

ERRORS
     3  Internal URL answers with a 4xx or 5xx error  broken-page
        https://example.com/old-offer  404; linked from 12 pages, e.g. https://example.com/
        …
WARNINGS
     4  Redirect chain (two or more hops)  redirect-chain
        http://example.com/blog  2 hops: http://example.com/blog -> https://example.com/blog -> https://example.com/blog/
        …

7 errors, 31 warnings, 58 notices
```

## Install

### Download it

Each published version comes with executables on the
[Releases page](https://github.com/IvanChesa/crawlroad/releases). They need
nothing else installed.

| System | File |
|--------|------|
| Windows (x64) | `crawlroad-windows-x64.zip` |
| macOS, Apple silicon (M1 or later) | `crawlroad-macos-arm64.tar.gz` |
| macOS, Intel | `crawlroad-macos-x64.tar.gz` |
| Linux (x64) | `crawlroad-linux-x64.tar.gz` |
| Linux (arm64) | `crawlroad-linux-arm64.tar.gz` |

#### Open it without a terminal

Unpack what you downloaded and, in the folder that comes out, open the file next to the
program. [The application](#in-the-browser-crawlroad-ui) opens in your browser.

| System | What to do |
|--------|------|
| Windows | Right-click the zip, "Extract all…", and double-click `Open Crawlroad.cmd` |
| macOS | Double-click the download, and then `Open Crawlroad.command` |
| Linux | Extract it, and open `Open Crawlroad.sh`. In GNOME (Ubuntu, Fedora): right-click, "Run as a Program". Others ask what to do with it: run it, or execute it |

It also opens a window with some text, except in some Linux desktops. Leave it there
while you work: closing it closes Crawlroad. If a crawl is running, what it has read is
kept.

**The first time, your system will warn you.** Neither the program nor that file is
signed, so it cannot tell you who made them. [Check the download](#check-the-download)
if you want to be sure that it is the one of this page. Then:

- **Windows** says that it protected your PC, or asks if you are sure that you want to
  open the file. Choose "More info" and "Run anyway", or "Open". If Smart App Control
  is on, it can block the program, and it has no exceptions for a single one: do not
  turn it off for Crawlroad.
- **macOS** says that it was not opened. Close the warning with "Done", go to System
  Settings > Privacy & Security, and at the end of that page choose "Open Anyway". It
  can ask twice, for `Open Crawlroad.command` and for `crawlroad`: then do it again and
  open the first one once more. Apple [explains
  it](https://support.apple.com/en-us/102445). Whoever prefers a terminal can do the
  same with one command, only for that folder:
  `xattr -dr com.apple.quarantine crawlroad-macos-arm64`.

These steps let through these two files, and nothing else. No protection of the
computer has to be turned off.

#### Use it in a terminal

**Windows.** In the extracted folder, right-click, "Open in Terminal", and run:

```powershell
.\crawlroad.exe https://example.com
```

To use it from any folder, add its folder to your `PATH`.

**macOS and Linux.** In a terminal, with the file for your system:

```sh
curl -LO https://github.com/IvanChesa/crawlroad/releases/latest/download/crawlroad-macos-arm64.tar.gz
tar -xzf crawlroad-macos-arm64.tar.gz
./crawlroad-macos-arm64/crawlroad https://example.com
```

macOS does not warn about what is downloaded with `curl`. To use it from any folder,
move `crawlroad` to one in your `PATH`, such as `/usr/local/bin`.

On Linux the program uses the system's root certificates. A desktop or a server
has them; a minimal container may need the `ca-certificates` package.

#### Check the download

Each release has a `SHA256SUMS` file. Your
file's sum must be the one listed there:

```sh
Get-FileHash crawlroad-windows-x64.zip            # Windows (PowerShell)
shasum -a 256 crawlroad-macos-arm64.tar.gz        # macOS
sha256sum crawlroad-linux-x64.tar.gz              # Linux
```

### With cargo

You need [Rust](https://rustup.rs) 1.89 or newer and, on macOS and Linux, a C
compiler. This installs the current code of this repository:

```sh
cargo install --locked --git https://github.com/IvanChesa/crawlroad
```

Once the [`crawlroad` crate](https://crates.io/crates/crawlroad) is on
crates.io, this installs the latest published version:

```sh
cargo install --locked crawlroad
```

Or from a clone of this repository:

```sh
cargo install --locked --path .
```

## Use

```sh
# Crawl a site and print the summary
crawlroad https://example.com

# Save everything: a report to read, and the data as CSV and JSON
crawlroad https://example.com --output report

# Also test the external links, and the files that pages load from other sites
crawlroad https://example.com --check-external

# Only the pages and their images: no CSS, scripts nor fonts
crawlroad https://example.com --no-resources

# Go easy on a slow server: 2 requests at a time, 500 ms apart
crawlroad https://example.com --concurrency 2 --delay 500

# Only the blog
crawlroad https://example.com/blog/ --include '/blog/'

# Only the URLs of a list, or only the ones in the sitemaps
crawlroad https://example.com --list urls.txt
crawlroad https://example.com --sitemap-only

# A staging site that asks for a cookie (see below)
crawlroad https://staging.example.com --header '@headers.txt'

# Write a sitemap.xml with the pages that can be indexed
crawlroad https://example.com --save-sitemap sitemap.xml

# With the settings of a file (see below)
crawlroad https://example.com --config client.toml

# In CI: fail the job when there are errors
crawlroad https://staging.example.com --fail-on error

# What has changed between two crawls (see below)
crawlroad diff last-week today --output changes

# Crawl again and compare with an earlier crawl. In CI: fail only for what is new
crawlroad https://example.com --output today --baseline last-week --fail-on error

# What does this rule mean, and how do I fix it?
crawlroad explain broken-page

# The summary and the report in Spanish
crawlroad https://example.com --output report --lang es
```

Run `crawlroad --help` for every option.

### In the browser: `crawlroad ui`

```sh
crawlroad ui
```

It opens an application in your browser. Write the address of a site and watch the
crawl go. When it ends, each problem is a box of a strip: what it means, how to fix it
and on which URLs, one after another until the end, where the report is.

![The application with a finished crawl: on the left, a strip with one box for each problem and how many URLs have it; on the right, what the first problem means, how to fix it and the URLs that have it](docs/app.png)

- **Everything stays on your computer.** The application comes inside the program,
  which only answers to your browser. It asks nothing of the network but the site that
  you crawl.
- **The crawls are kept** in the folder `Crawlroad` of your user, or in the one of
  `--folder`, until you delete them. Two crawls of a site can be compared.
- **The files are the same**: `report.html`, the CSV files, `crawl.json` and the
  sitemap. A `crawl.json` made on the command line can be added too.
- **Closing the tab does not close the program.** Quit it from Settings, with
  Ctrl+C in the terminal, or closing the window of the terminal.

In English and Spanish. The settings file of `--config` is only for the command line for
now. `--no-browser` prints the address instead of opening it, and `--port` changes the
port.

`--lang es` puts in Spanish what is there to be read: the summary, the reports
and `crawlroad explain`. The data (`crawl.json` and the CSV files), `--help` and
the error messages are always in English, so scripts work the same with any
language.

### Only some URLs: `--list` and `--sitemap-only`

Both ask for the URLs that are named, and for the ones they redirect to, without
following links. They are for checking the pages of a migration, the ones that
have just been fixed, or what a sitemap says.

```
# What changed this week. Blank lines and the ones with # do not count
https://example.com/new-offer
/blog/first-post
/old-address
```

- **`--list FILE`** reads a text file with one URL or path of the site on each
  line. With `--list -` they come from another program:
  `other-program | crawlroad https://example.com --list -`. A line that is not a
  URL of the site is an error, and nothing is crawled. The list wins over the
  `exclude` of the settings file.
- **`--sitemap-only`** reads the sitemaps where a normal crawl looks for them.
  `--include` and `--exclude` choose among their URLs. If there is no sitemap, or
  nothing in it is left, it is an error.

Such a crawl does not see the whole site, so what needs it is not checked:
`orphan-page`, `deep-page`, `few-inlinks`, `only-nofollow-links`,
`not-in-sitemap`, `near-duplicate-content`, `thin-content`, `no-404-status`,
`broken-external-link`, `broken-resource`, `heavy-image` and `short-cache` do not
run, there is no click depth nor link score, and images, CSS, scripts and fonts are
not requested. The other rules run as always, and what they
say about links or duplicates counts only the pages of the crawl. The summary and
the report say it.

Neither goes with `--max-depth`, `--check-external` or `--save-sitemap`, nor with
the other. `--list` does not go with `--include` and `--exclude` either, nor
`--sitemap-only` with `--no-sitemap`.

### Private sites: `--header`

To crawl a staging site or a private area of your own, add the headers that it
asks for, such as a cookie or a token. Keep them in a file, one per line:

```
Cookie: session=8f2c…
X-Preview: yes
```

```sh
crawlroad https://staging.example.com --header '@headers.txt'
```

The quotes matter in PowerShell, where `@` has a meaning of its own. `--header
'Name: value'` also works, but what you type stays in the history of the terminal:
for a secret use the file, or an environment variable that is already set.

```sh
crawlroad https://staging.example.com --header "Cookie: session=$SESSION"      # sh
crawlroad https://staging.example.com --header "Cookie: session=$env:SESSION"  # PowerShell
```

With a variable, the value is still in the list of processes of the computer while
the crawl runs. With the file, it is not. Do not put that file in a repository.

- **They are sent only to the origin of the URL you give**: the same `https://`,
  host and port. Not to other sites nor to other hosts of yours, `www.` included,
  and not after a redirect that leads there. If the site is at
  `https://www.example.com`, give that address.
- **Their values are not written anywhere**: not in the files, the summary or the
  errors, only their names. What the site answers is saved as always, so a page
  that shows the value of a cookie takes it to the results.
- For the User-Agent there is `--user-agent`. A name and a password go in the URL
  (`https://user:password@example.com`), and are treated the same way.
- They are for your own sites. Crawlroad has nothing to get around a block.

### Settings for a site: `crawlroad.toml`

What you always want for a site can live in a file instead of in every command:
other limits for the rules, rules you do not need, URLs to leave out.

```toml
# Never follow links that match one of these regular expressions
exclude = ['/tag/', '\?sort=']

# The numbers behind the rules
[limits]
title_max = 65
slow_ms = 1000

# Rules that do not matter on this site
[rules]
multiple-h1 = false
missing-canonical = false

# Data to take from every page (see below)
[extract]
price = { css = '.price' }
```

Every part is optional. With single quotes, a regular expression is written as
it is, without doubling its backslashes.

| Limit | Default | Rule |
|-------|---------|------|
| `title_min`, `title_max` | 20, 60 | `title-too-short`, `title-too-long` (characters) |
| `description_min`, `description_max` | 70, 160 | `description-too-short`, `description-too-long` (characters) |
| `slow_ms` | 2000 | `slow-response` (milliseconds) |
| `near_duplicate_percent` | 90 | `near-duplicate-content` (from 50 to 100) |
| `words_min` | 50 | `thin-content` (words of its own; with fewer than these, a page is not compared for `near-duplicate-content` either) |
| `deep_clicks` | 4 | `deep-page` (clicks from the start page) |
| `inlinks_min` | 2 | `few-inlinks` (pages that link to one) |
| `inlinks_site_min` | 20 | `few-inlinks` (with fewer indexable pages than this, the site is not checked) |
| `image_kb` | 500 | `heavy-image` (KB, as it travels) |
| `uncompressed_kb` | 2 | `no-compression` (KB; what is smaller is left alone) |
| `cache_days` | 7 | `short-cache` (days) |

- **Where it is looked for.** `crawlroad.toml` in the folder where you run the
  command, and nowhere else. `--config FILE` reads another one instead. When a
  file is used, the summary says so.
- **What wins.** The command line. If you pass `--exclude`, the exclusions of
  the file are not used; its limits and rules still are.
- **Mistakes are not ignored.** A setting, a limit or a rule that does not exist,
  or a value that makes no sense, stops the program with an error and exit
  status 2 before anything is crawled.
- **Rules that are off** do not appear anywhere and do not count for
  `--fail-on`. The report says which ones they were.
- **The results say what was used.** `crawl.json` and the report carry the
  settings and the command that repeats the crawl. When the command also needs
  the file, they have what to put in it. Neither the name nor the folder of your
  file is saved.

With exclusions, here or in `--exclude`, orphan pages are still looked for in the
rest of the site. The link that an orphan lacks may be in a page that was left out,
so the finding says how many there are. With `--include` or `--max-depth` they are
not looked for. `crawlroad explain` always gives the default limits.

### Take data from the pages: `[extract]`

Prices, authors, dates, the ID of an analytics tag: name a field in
`crawlroad.toml` and say where it is, with a CSS selector or a regular expression.

```toml
[extract]
price = { css = '.product .price' }
author = { css = 'meta[name="author"]', attribute = 'content' }
sku = { regex = 'SKU: (\w+)' }
```

- `css` takes the text of each element that matches or, with `attribute`, the
  value of that attribute.
- `regex` looks in the HTML as the server sends it. It takes the first group in
  parentheses or, without one, all that matches.
- The results are in `extracted.csv`, one row per page and one column per field,
  with ` | ` between several values; in `crawl.json`, in the `extracted` of each
  page; and in the sheet of each URL of the report. The summary says on how many
  pages each field was found.
- Up to 100 values of a field are kept for each page, and 5,000 characters of each.
- A selector or an expression that is not valid is an error before the crawl
  begins. One that needs more than 5 seconds on a page is not looked for any more:
  the summary says so, and in `crawl.json` its value is `null` instead of a list.

### Write a sitemap: `--save-sitemap`

`--save-sitemap sitemap.xml` writes a sitemap with the HTML pages of the crawl that
answer 200 and can be indexed: no `noindex`, no canonical to another URL, nothing
that robots.txt blocks. It has only addresses. A crawl does not know when a page
changed, so there is no `lastmod`, and no `priority` nor `changefreq`, which
[Google ignores](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap).

- A sitemap is for one origin. If the start URL redirects to `www.`, it is for
  that one. The pages of other origins are left out, and it says how many.
- With more than 50,000 URLs or 50 MB, the limits of the protocol, there are
  several files (`sitemap-1.xml`, `sitemap-2.xml`…) and the one you named is their
  index. It expects them at the root of the site.
- **It is not written if the crawl was cut**, by `--max-pages` or with Ctrl-C: half
  a sitemap would look like a whole one. The exit status is 2. If some URLs gave
  no answer, a server error or an answer that cannot be read, it is written and it
  says so.
- The file you name is replaced if it exists. The numbered ones only if an earlier
  crawl made them: with any other file in their place, nothing is written.

### What you get with `--output`

| File         | One row per | Contents |
|--------------|-------------|----------|
| `report.html`| (crawl)     | the report: a page to read and to hand over |
| `pages.csv`  | URL         | status, redirect target, click depth, response time, indexability and why, title, description, h1, canonical, robots directives, word count, links in and out, [link score](#the-link-score), compression, cache, how many pages load it… |
| `links.csv`  | link        | source, target, anchor text, nofollow, status of the target, what else the page calls the target, whether it counts for the link score |
| `issues.csv` | issue       | severity, rule, URL, detail |
| `extracted.csv` | HTML page | the fields of `[extract]`, when there are any |
| `changes.html`, `changes.csv` | (two crawls), change | with `--baseline`, [what has changed](#what-has-changed-crawlroad-diff-and---baseline) |
| `crawl.json` | (crawl)     | the data of the CSV files in one, with the settings of the crawl and [what is needed to compare it with another](#crawljson-a-crawl-to-keep) |

The files take their place when all of them are written: if the program is stopped
half-way or the disk fills up, the ones of the crawl before stay as they were. What
was being written is in files that end in `.part`, which the next crawl replaces. If
one is open in a program that does not let go of it, such as a spreadsheet, the
others are replaced, and it says which one is still the old one.

Two crawls of a site that has not changed give the same files, except for the times,
the dates and a random word that `report.html` has for security. URLs are in the
order in which they were found, whichever answers first.

### `crawl.json`: a crawl to keep

It is the file for other programs, and the one to keep to see later what has changed.
The next crawl with the same `--output` replaces it: give each one its folder.

What makes it possible to compare two:

- **`format`** is the number of the format: 1. It goes up when a program that knows the
  one before would take something for what it is not: a field that goes away, that
  changes its name or its meaning, or without which the others are not understood. New
  fields that can be ignored do not make it go up, so leave out what you do not know.
  - Crawlroad reads its own format and all the ones before. A file with a higher number
    is refused, saying which version wrote it.
  - The files of version 0.1.0 have no `format`. They are read too, and judged by what
    that version did: 38 rules, with the limits they had.
- **`rules`** says what the pages were judged with. `run` has the rules that did their
  work, each with its revision: a number that goes up when the rule starts to find other
  things on the same site. `not_run` has the ones that did not, because they were off, the
  settings left out what they need or the crawl was cut before. `limits` has every limit
  with its value. If a rule is not in `run` in both, or not with the same revision and
  the same limits, a difference in what it found says nothing about the site.
- **What an issue is about.** An issue is the same in two crawls if its `code` and its
  `url` are. A few are told once although they are on many URLs, and their `url` is an
  example that can be another next time. Those have `about`, which goes in the place of
  `url`: the server (`example.com`), the server and the kind of file (`example.com
  script`), the origin (`https://example.com`), the target of a `meta refresh`, or the
  first URL of a loop in alphabetical order. It is left out if it is that same `url`.
- **How it was crawled** is in `crawl.settings`, and `crawl.truncated` and
  `crawl.interrupted` say if it was cut. A URL that is not in the file was not visited,
  which is not the same as being solved.

[`crawlroad diff`](#what-has-changed-crawlroad-diff-and---baseline) does it with all of that.

It is not small: 10,000 pages with 100 links each are 300 MB, which Crawlroad reads in
a second or two. Compressed with gzip, as `crawl.json.gz`, they are 8 MB, and
`crawlroad diff` and `--baseline` read it just the same.

### The report

`report.html` is one file. Open it in a browser, or send it to whoever has to
fix the site: it works offline, loads nothing from the network and prints well.

![The top of a report: the site that was crawled, a one-sentence verdict, how many errors, warnings and notices there are, and the first rows of the depth map](docs/report.png)

It has four parts:

- **Depth map**: one mark per URL, in rows by how many clicks it is from the
  start page. The marks show what each URL answered or what needs fixing on it.
  With `--list` and `--sitemap-only` there are no clicks to count: it is one row.
- **What to fix**: the rules that found something, errors first. Each one says
  what it means, why it matters, how to fix it and on which URLs.
- **All URLs**: a table to search, filter and sort. Any URL, here or on the
  map, opens a sheet with everything known about it: its issues, its texts, the
  way to it from the start page and the pages that link to it.
- **About this crawl**: when and how it was done, what was left out, the limits
  behind the rules and a command that repeats it.

The report has the addresses and texts of the site, so treat it like the site
itself if that is private. It does not have the user name and password of a
start URL such as `https://user:password@example.com`, the values of your
`--header`, nor any path of your computer. It is in English, or in Spanish with `--lang es`.

### What has changed: `crawlroad diff` and `--baseline`

```sh
crawlroad diff last-week today --output changes
```

It compares two crawls of the same site, first the older one. Each one is a
`crawl.json` or the folder of `--output` that has it, and it can be from an earlier
version of Crawlroad. It prints a summary and, with `--output`, writes two files:

- `changes.html`, a page like the one of the crawl: one file, that works offline. It
  starts with a verdict, such as "Worse than before". Then come the pages that search
  engines can no longer index, the ones they can index now, the problems that are new
  and the ones that were solved, and a table with every URL that has changed.
- `changes.csv`, one row for each thing that changed. `change` says which:

  | `change` | What the row is |
  |----------|-----------------|
  | `url_new`, `url_gone`, `url_changed` | a `field` of a URL, with the names of `pages.csv`, and its value in the `previous` crawl and in the `current` one |
  | `url_not_compared` | the same, for a URL that only one of the crawls could tell about |
  | `problem_new`, `problem_solved` | a problem, with its `severity`, its `code` and its `detail` |
  | `problem_gone_with_page` | a problem that nobody solved: its page is gone, or can no longer be indexed |
  | `problem_not_compared` | a problem that only one of the crawls could have found |

  In the rows of the problems, `previous` and `current` say if each crawl found it:
  `yes` or `no`. The last column, `not_compared_because`, has the reason when there
  is one: `rule` (the check only ran in one), `rule_revision` (it is not the same check
  in the two versions), `limit` (it was measured with another number), `other_rule`
  (another check, that only ran in one, tells it in its place), `whole_site` (it
  needs all of the site, and one of the crawls did not see it all) or why one of the
  crawls did not look at that URL: `cut`, `start_url`, `mode`, `list`, `max_depth`,
  `filters`, `include_subdomains`, `check_external`, `check_resources`,
  `respect_robots`, `sitemaps` or `version`.

What counts:

- **Something is new, solved or gone only if both crawls could have seen it.** If one
  of them was cut, or had other settings, what only the other could see is told apart,
  with the reason. It is neither good nor bad news.
- Of each URL it compares the answer, the redirect, if it can be indexed and why not,
  the canonical, the title, the description and the main heading. Not the times, the
  sizes nor the rest of the text, which change every time.
- A redirect is not a lost page, and it does not make a site worse. What does is a page
  that can no longer be indexed or a new error.
- They are compared as they are given. If the first one is the later one, it says so:
  what it tells as new was there before.
- Two crawls of different sites are refused, with exit status 2. `example.com` and
  `www.example.com`, or `http` and `https`, are the same site, but their URLs are not
  the same URLs.

With `--fail-on`, the exit status is 1 if there are **new** problems of that level, or
worse. The ones that were there do not count, nor the ones that cannot be compared.

**`--baseline` does it at the end of a crawl**: it compares the crawl with an earlier
one, and adds `changes.html` and `changes.csv` to the files of `--output`. The earlier
one is read before the crawl starts. If it cannot be used, nothing is requested nor
written. So it can be the same folder:

```sh
crawlroad https://example.com --output report --baseline report
```

- In the same folder, each crawl is compared with the one before. **A new error then
  fails only once**: the next time it was already there. To fail until it is fixed,
  keep the crawl that you take as good in a folder of its own.
- The first time there is nothing to compare with: crawl once without `--baseline`.
- Without `--baseline`, the `changes` files of an earlier crawl stay in the folder.
- If you stop the crawl with Ctrl-C, what it reached is compared, and the new problems
  found there count for `--fail-on`. If the baseline is in the folder of `--output`, it
  stays as it was: half a crawl does not take the place of a whole one.

### The link score

It says how much the links of the site point to each page. It is
[PageRank](https://en.wikipedia.org/wiki/PageRank) worked out only with the
links of the crawl, and 1 is the average page of the site: a page with 3 gets
three times as much as the average one.

```
score = 0.15 + 0.85 × (what its links bring + what pages without links share out)
```

- Each page that links to it brings its own score divided by the number of pages
  it links to.
- The pages that link to no other share out their score among all: the sum of
  their scores divided by the number of pages.

For example, a start page that links to a shop and a blog, which only link back
to it. The start page has 1.46 and the other two 0.77 each: 0.15 + 0.85 × (0.77 +
0.77) = 1.46, and 0.15 + 0.85 × (1.46 / 2) = 0.77.

To check a page of yours, take the rows of `links.csv` with `yes` in
`counts_for_score`: they are the links between two different HTML pages of the
site that answered 200, without `nofollow`. Several from one page to another count
once, and a link to a redirect counts for the page at its end. The scores are in
the `link_score` column of `pages.csv`, with two decimals, and in the sheet of
each page in the report. Two crawls that find the same pages and links give the
same scores.

It compares pages of one site and one crawl. It knows nothing of links from other
sites, and it is not a figure that Google gives or uses. If the crawl is cut
short, so is the score.

### What a rule means

Every issue carries the code of its rule, such as `redirect-chain`.
`crawlroad explain <RULE>` says what the rule means, why it matters and how
to fix it, without crawling anything:

```
$ crawlroad explain redirect-chain

Redirect chain (two or more hops)
warning  redirect-chain

What it means
  This URL redirects to another one that also redirects: it takes two or more
  redirects to get to the end. Each chain is reported once, on its first URL.

Why it matters
  Every redirect adds a wait before the page appears, and search engines may
  give up on very long chains.

How to fix it
  Redirect the first URL straight to the final one, and do the same with the
  ones in between. Then update the links that still use the old addresses.
```

`crawlroad explain`, without a rule, lists them all. With a code that does
not exist it suggests the closest ones and exits with status 2.

## What it checks

**Errors**: broken for users or search engines.

| Rule | Meaning |
|------|---------|
| `broken-page` | Internal URL answers with a 4xx or 5xx error |
| `fetch-error` | Internal URL could not be fetched (timeout, DNS, TLS…) |
| `redirect-loop` | Redirect that never ends |
| `unreadable-answer` | Page that answers 200 and cannot be read: bad or unknown compression, or a connection that breaks half-way |
| `missing-title` | Page without a `<title>` |
| `canonical-broken` | Canonical points to a URL that is not a 200 page |
| `noindex-in-sitemap` | Sitemap lists a noindex page |
| `sitemap-non-200` | Sitemap lists a URL that redirects or fails |
| `mixed-content` | HTTPS page loads resources over HTTP |
| `broken-resource` | CSS, script or font that a page loads and does not get |
| `hreflang-invalid-code` | hreflang with a language or region that does not exist, such as `en-UK` |
| `hreflang-broken-target` | hreflang points to a URL that redirects, fails or cannot be indexed |
| `hreflang-missing-return` | Pages name this one in their hreflang and it does not name them |
| `hreflang-canonicalised` | hreflang names this page for a language, but its canonical is another URL |
| `meta-refresh-loop` | A `meta refresh` that does not wait and leads back to the same page |
| `structured-data-unreadable` | JSON-LD that is not valid JSON; it says where it fails |

**Warnings**: probably hurting.

| Rule | Meaning |
|------|---------|
| `redirect-chain` | Redirect chain of two or more hops |
| `internal-redirect-link` | Internal links point to a URL that redirects |
| `meta-refresh` | A `<meta http-equiv="refresh">` sends people to another URL |
| `case-duplicate` | Same page at two URLs that only differ in upper and lower case |
| `trailing-slash-duplicate` | Same page with and without a slash at the end of its URL |
| `parameter-duplicate` | Same page at URLs that differ in the order of their parameters or in some that change nothing (`utm_source`, a session…) |
| `tracked-internal-link` | Internal links with campaign parameters, such as `utm_source` or `gclid` |
| `broken-external-link` | External link target answers with an error (needs `--check-external`) |
| `duplicate-title`, `duplicate-description`, `duplicate-content` | Shared by several indexable pages. The pages of one list can share the first two |
| `near-duplicate-content` | At least 90% of the text is the same as on another indexable page |
| `soft-404` | Page that says "not found", but answers 200 |
| `no-404-status` | An address that does not exist gets a page, or a redirect to one, and not a 404 |
| `multiple-titles`, `multiple-descriptions`, `multiple-canonicals` | The tag appears more than once, or the canonical of the HTML and that of the `Link` header are different |
| `missing-description`, `missing-h1` | The page has none. In an `<h1>` with only an image, its `alt` counts |
| `orphan-page` | In the sitemap, but no page links to it |
| `link-without-text` | Internal links with no text, `alt`, `aria-label` or `title` |
| `paginated-canonical` | Second page of a list, or a later one, whose canonical is the first |
| `http-page` | Page served over plain HTTP (sites on your own computer are left out) |
| `image-missing-alt` | Images without an `alt` attribute |
| `missing-lang`, `missing-viewport` | No `lang` on `<html>`; no viewport meta tag |
| `hreflang-missing-self` | The page names its versions in other languages, but not itself |
| `heavy-image` | Image of more than 500 KB that a page shows |
| `no-compression` | HTML, CSS or scripts sent without gzip, Brotli or deflate |
| `structured-data-missing-property` | JSON-LD without a property that Google requires for a rich result |

**Notices**: good to know, often intentional.

`title-too-long` (over 60 characters), `title-too-short` (under 20),
`description-too-long` (over 160), `description-too-short` (under 70),
`multiple-h1`, `missing-canonical`, `canonicalised`, `noindex`,
`blocked-by-robots`, `not-in-sitemap`, `slow-response` (over 2 s),
`deep-page` (more than 4 clicks from the start), `no-sitemap`,
`no-robots-txt`, `generic-link-text` ("click here", "leer más"…),
`few-inlinks` (only one page links to it), `only-nofollow-links`,
`hreflang-missing-x-default`, `short-cache` (CSS or scripts kept for less than 7
days), `no-store-page` (pages for search results sent with `no-store`),
`missing-hsts`, `thin-content` (fewer than 50 words of its own).

**What pages load** is told once for each file, with how many pages use it, and
not once for each page. What depends on the server is told once for each server:
`no-compression` and `short-cache` for each kind of file, `no-store-page` and
`missing-hsts` for all its pages. None of those four looks at sites on your own
computer.

**The text of its own** of a page is what is left without menus, footer, sidebars
and forms (`<nav>`, `<footer>`, `<aside>`, `<dialog>`, `<select>` and their ARIA
roles) and without the blocks that the start page and at least half of the pages
repeat, whatever their tag. Each language has its own. `thin-content` and
`near-duplicate-content` look at that text, so the menus do not make short pages
alike. In languages that do not put spaces between words, such as Chinese, each
character counts as one.

**Near duplicates.** Two pages are compared by their runs of three words: 95% means
that 95 of every 100 words of each page are in a run that the other has too. Not
reported: pages with exactly the same text (`duplicate-content` has them), with a
canonical to another URL or `noindex`, the pages of one list and the ones that
hreflang joins, such as the same page for two countries.

**Pages that say "not found"** are known by a whole sentence in their title, their
`<h1>` or their text ("Page not found", "La página que buscas no existe"), and only
if they say little else: an article about 404 errors is not one. That works in
English and Spanish. In any other language, by comparing them with what the site
answers to [an address that does not exist](#how-it-behaves).

**The same page at several URLs** is only a problem when more than one can be
indexed. If the others redirect to one, or have it as their canonical, nothing is
reported, and neither is a URL just for having upper case, a slash or parameters.
Two URLs are taken for the same page when they have the same text, or the same
title and `<h1>`. A parameter that is not a known one for campaigns or sessions has
to prove that it changes nothing: the URL without it is in the crawl and has
exactly the same text. Each of these rules is told once for each host, with how
many URLs have it. The rules on duplicates do not repeat what they say.

**`meta refresh`**: the pages that go to the same URL are told once. A page that
only reloads itself from time to time is not reported. One that sends people on
without waiting is taken for a redirect: it is not indexable, and its title, its
headings and its text are not checked, because nobody reads them.

**Canonicals** are read from the HTML and from the `Link` header, which is the
only place for that of a PDF. If both have one, that of the HTML counts.

**hreflang** is read from the HTML, the `Link` header and the sitemaps, and the
three are taken together. A site that does not use it gets none of these rules.
A version that the crawl did not visit (another site, the URL limit, an
exclusion) is not judged. A problem between two pages is reported once, on the
page that is named, with how many pages name it.

**Structured data** is only read from JSON-LD. **Microdata and RDFa are not
read**, so a page that uses them gets neither types nor problems: check those
with Google's [Rich Results Test](https://search.google.com/test/rich-results).
A site without structured data gets none of these rules.

What is required is what
[Google's documentation](https://developers.google.com/search/docs/appearance/structured-data/search-gallery)
said on 2026-12-27, for these types and no others:

| Type | What has to be there |
|------|----------------------|
| `BreadcrumbList` | `itemListElement` and, in each element, `position`, `name` and `item` (the last one can do without `item`) |
| `Product` | `name` and one of `offers`, `review` or `aggregateRating`; in an `Offer`, `price`; in an `AggregateOffer`, `lowPrice` and `priceCurrency` |
| `ProductGroup` | `name` |
| `LocalBusiness` and its kinds (`Restaurant`, `Dentist`…) | `name`, `address` |
| `Event` and its kinds (`MusicEvent`, `Festival`…) | `name`, `startDate`, `location` and, unless it is online, its `address` |
| `Recipe` | `name`, `image` |
| `VideoObject` | `name`, `thumbnailUrl`, `uploadDate` |
| `JobPosting` | `title`, `description`, `datePosted`, `hiringOrganization`, `jobLocation` with its `addressCountry` (or, for remote jobs, `applicantLocationRequirements`) |
| `Course` | `name`, `description` |
| `SoftwareApplication`, `MobileApplication`, `WebApplication` | with ratings or reviews: `name`, `offers.price`. Without them there is no rich result to lose, and nothing is reported |
| `QAPage` | `mainEntity` with `name` and `answerCount`; in each answer, `text` |
| `ProfilePage` | `mainEntity` with `name` |
| `DiscussionForumPosting`, `SocialMediaPosting` | `author` with `name`, `datePublished` and, without a `url`, one of `text`, `image` or `video` |
| `Book`, `Movie`, `Organization`, `Game`, `Episode`, `HowTo`, `MediaObject`, `MusicPlaylist`, `MusicRecording`, `CreativeWorkSeason`, `CreativeWorkSeries` | only with ratings or reviews, which can give them stars: `name` |
| `Review` | `author`, `reviewRating.ratingValue` and, when it is not inside what it reviews, `itemReviewed` with `name` |
| `AggregateRating` | `ratingValue`, `ratingCount` or `reviewCount` and, when it is not inside what it rates, `itemReviewed` with `name` |

- **Not reported**: what Google only recommends; types for which it requires
  nothing (`Article`, or `Organization` without ratings); types that no longer
  have a rich result (`FAQPage`, or `HowTo` without ratings); and any other. The
  sheet of the URL in the report lists every type found, checked or not.
- Whether the values make sense is not checked: only that they are there and are
  not empty. The Rich Results Test looks at more things.
- Only the things that a page is about are checked, not the ones that are there
  to complete another, such as the shop in the `seller` of an offer.
- Each page has one finding with all it lacks. It says how many other pages lack
  the same: with many, the mistake is in the template.
- Only the pages that can be indexed are checked, and only the items with
  schema.org as their `@context`.
- More than 1 MB of JSON-LD in a page is not read. The report says so.

## How it behaves

- **It obeys robots.txt**, including `Crawl-delay`, under the user agent
  token `crawlroad`. A disallowed URL is recorded and never requested.
  `--ignore-robots` turns this off; use it on your own sites.
- **It identifies itself** as `crawlroad/<version>` with a link to this
  repository. Change it with `--user-agent`.
- **`example.com` and `www.example.com` are one site.** Other subdomains
  are external unless you pass `--include-subdomains`.
- **Redirects are never followed silently.** Each hop is its own row, so
  chains and loops show up as they are.
- **A `meta refresh` is followed too**: like a redirect if it does not wait, and
  like a link if it does. The ones inside `<noscript>` are left out. With `--list`
  and `--sitemap-only`, which do not follow links, only the first ones are followed.
- **Sitemaps** are found through robots.txt, or at `/sitemap.xml`. Sitemap
  indexes and gzipped files are read. URLs listed there that no page links
  to are fetched at the end and reported as orphans.
- **Versions in other languages** that only hreflang names are fetched at the
  end too, if they are on the same site. Their links are not followed.
- **CSS, scripts and fonts** are requested last, once each, however many pages
  load them: the ones in the HTML of the pages that were reached by links, and
  the fonts and other style sheets that the CSS of the site names. They follow
  the same rules as everything else: robots.txt, `--delay`, `--include`,
  `--exclude`, `--max-depth` and the limit of URLs, which counts them. As they go
  last, they never take the place of a page. The ones on other sites are only
  requested with `--check-external`. A site usually has a few dozen; to save those
  requests, `--no-resources`.
- **One address that does not exist** is requested at the end, to see whether the
  site answers 404: `crawlroad-asks-for-a-page-that-does-not-exist`, next to the
  start page. It is one request per crawl, always the same, and it obeys
  robots.txt, `--include` and `--exclude`. It is not one of the URLs of the crawl:
  what it got is in `crawl.missing_page` of `crawl.json`. To do without it, turn
  off `soft-404` and `no-404-status` in `crawlroad.toml`.
- **Only what is read is downloaded.** That is the HTML and the CSS. For images,
  scripts and fonts the headers are enough, unless they do not say the size.
- **The order does not depend on the server.** Several requests are made at once,
  but what they bring is written down in the order in which it was asked for. So where
  `--max-pages` cuts, and which page is given as an example, is always the same.
- **Click depth** is the shortest path from the start URL; following a
  redirect costs no click.
- **It does not run JavaScript.** It sees the HTML the server sends, which
  is what you want to audit first. Content that only exists after scripts
  run is invisible to it.

## Not there yet

- JavaScript rendering
- Images other than those in `<img src>`: `srcset`, `<picture>` and the
  backgrounds in the CSS are not requested
- Files that scripts load by themselves, and the fonts named in the CSS of other
  sites
- Structured data in microdata and RDFa
- `soft-404` by its words in languages other than English and Spanish

## Development

```sh
cargo test          # unit tests and an end-to-end crawl of a local test site
cargo clippy --all-targets -- -D warnings
cargo fmt
```

The code is three stages, one module each: `crawler` records what is
there, `checks` decides what is wrong, `report` prints and writes it.
The rules are in families, one file each in `src/checks/`:
[how to add a rule](docs/ADDING-RULES.md). `diff` compares two crawls. The
HTML reports are in `src/report/`: `html.rs` and `changes/html.rs` put together
the files in `assets/`. `crawlroad ui` is a local server, in `src/server/`, and an
Angular application, [in `app/`](app/README.md), that is embedded already built.

## License

[MIT](LICENSE), except what comes from others:

- The typefaces inside the HTML reports and the application: Barlow and Barlow
  Condensed, by Jeremy Tribby, under the
  [SIL Open Font License 1.1](src/report/assets/fonts/OFL.txt).
- What the application is built with, that travels inside the program: Angular
  (MIT), RxJS (Apache 2.0) and tslib (0BSD). Their licences are in
  [`licences.txt`](src/server/page/licences.txt).

Your reports are yours: none of these licences puts conditions on what you do
with them.
