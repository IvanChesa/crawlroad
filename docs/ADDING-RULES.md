# Adding a rule

Rules live in families, one per file: `src/checks/redirects.rs`,
`src/checks/metadata.rs`… A family file has all that is its own: the rules,
their limits, their logic, how they say what they found and their tests. The
texts are in the file with the same name in `src/explanations/`.

`src/checks/links.rs` is a short example with everything in it.

## A rule in a family that exists

1. **Texts.** In `src/explanations/<family>.rs`, a `Texts` with the title, what
   it means, why it matters and how to fix it, in English and in Spanish. If a
   language is missing, it does not compile.
2. **The rule.** In `src/checks/<family>.rs`, a row in `FAMILY.rules`:
   `rule("my-rule", Severity::Warning, &texts::MY_RULE, ONLY_THE_PAGE)`. The last
   one is what the rule looks at besides the page: see "What a rule needs". A code
   has only lowercase letters, digits and hyphens: a `crawl.json` with any other is
   refused.
3. **Its logic**, in `check`, which ends in
   `issues.add("my-rule", &page.url, detail)`. `Site` has the crawl and what
   most rules ask for: `html_pages()`, `indexable_pages()`, `inlinks()`,
   `by_url`.
4. **What was found.** `Detail::None` when the rule says it all, one of the
   shared shapes of `src/detail.rs` when it fits, or a variant of the `Finding`
   of the family, with its phrase in both languages in `parts`.
5. **Tests**, in the same file. `checks::testing` has pages, links and crawls to
   start from, and `assert_said` checks a finding in English, Spanish and JSON.
6. **Does it need the whole site?** With `--list` and `--sitemap-only` links are
   not followed, and there are no images nor files. If the rule would then say
   something false, or nothing, add its code to `NEED_LINKS_FOLLOWED` in
   `src/checks/mod.rs`.
7. **Can it be that it did not look?** If a crawl can lack what the rule needs,
   because of its settings or because it was cut, say when in `could_look`, in
   the same file. Then that it found nothing is not taken for good news.
8. **Documentation.** `README.md` ("What it checks") and `CHANGELOG.md`.

### What a rule needs

Two crawls can look at a site in different ways. What a rule finds in only one of
them is new, or solved, only if the other would have found it too. For that, each
rule says what it looks at besides the page, or the file, that it tells about:

| `Need` | The rule… | If the crawls differ in it |
|---|---|---|
| `Limit(FEW_WORDS)` | compares with that number | what it finds in only one is not compared |
| `WholeSite` | looks at other pages: who links here, who has the same title… | it is not compared when one of the crawls was cut or left out part of the site |
| `Sitemaps` | looks at what the sitemaps list | it is not compared if one of them could not read them |
| `Rule(OTHER)` | leaves some problems to another rule, when that one runs | what the other rule tells is not solved |

`&[Need::Limit(FEW_WORDS), Need::WholeSite]`, for example. `ONLY_THE_PAGE` is for the
ones that say the same whatever the rest of the crawl is. There is no value by default:
without it, it does not compile. When in doubt, `WholeSite`: it is better not to compare
than to say that something was solved when it was not.

### When it is told once

Two crawls are compared by the rule and the URL of what they found. A rule that
speaks once of many URLs tells it on one of them, and that is an example: the
next crawl can have another. Use `issues.add_about("my-rule", Some(about), url,
detail)`, where `about` is what the problem really belongs to and stays the
same: a host, the target of the redirects… How many URLs there are does not go
in `about`: it is in the data of the finding.

### When a rule changes

If a rule starts to find other things on the same site, or stops finding some,
raise its number in `REVISIONS`, in `src/checks/mod.rs`. `crawl.json` carries it,
and two crawls are not compared on a rule with two revisions: what changed would
be the rule, not the site. A new phrase or another severity do not raise it, nor
does a limit: their values are saved too.

No order to keep: a new rule is reported after the older ones of its severity.
Do not add it to `VERSION_0_1`.

## A number people may want to change

Do not write it in the logic nor in the texts. Next to the rules:

```rust
pub(crate) const FEW_WORDS: Limit = Limit::new("words_min", 200, Unit::Number);
```

Add it to `FAMILY.limits`, read it with `site.limits.get(&FEW_WORDS)` and write
`{words_min}` where the texts say it. That is all it takes to work in
`crawlroad.toml`, in `crawl.json` and in the report. Add `Need::Limit(FEW_WORDS)` to
what its rules need, its name to `limit` in `src/report/changes/words.rs`, for when two
crawls have different ones (a test asks for it), and a row to the table of limits of
`README.md`.

## A new family

Two new files, `src/checks/<family>.rs` and `src/explanations/<family>.rs`, and
these lines in shared files:

| File | Lines |
|---|---|
| `src/checks/mod.rs` | `pub(crate) mod <family>;` and `<family>::FAMILY,` in `FAMILIES` |
| `src/explanations/mod.rs` | `pub(crate) mod <family>;` |
| `src/detail.rs` | if it has a `Finding`: its name in the `use`, a variant of `Detail` and its lines in `Detail::read` and `Detail::parts` |

When two branches add a family each, git may ask about these lines: keep both.

## Data the crawler does not record yet

`checks` only looks at what `crawler` wrote down. New data is a field in
`src/model.rs`, filled in `src/parse.rs` (the HTML) or `src/crawler.rs` (the
answer of the server). It comes out in `crawl.json`, a public format: note it in
`CHANGELOG.md`.

That file is also read, by this version and by later ones. So a field needs a
way to be read when it is not there:

- Left out when it has nothing to say:
  `#[serde(default, skip_serializing_if = "Option::is_none")]`.
- Always written, but the published versions did not have it: `#[serde(default)]`,
  if nothing false comes out of taking it for empty.

A new field does not change the number of the format. Taking one away, renaming
it or giving it another meaning does: see `src/saved.rs`.
