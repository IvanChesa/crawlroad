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
   `rule("my-rule", Severity::Warning, &texts::MY_RULE)`.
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
7. **Documentation.** `README.md` ("What it checks") and `CHANGELOG.md`.

No order to keep: a new rule is reported after the older ones of its severity.
Do not add it to `VERSION_0_1`.

## A number people may want to change

Do not write it in the logic nor in the texts. Next to the rules:

```rust
pub(crate) const FEW_WORDS: Limit = Limit::new("words_min", 200, Unit::Number);
```

Add it to `FAMILY.limits`, read it with `site.limits.get(&FEW_WORDS)` and write
`{words_min}` where the texts say it. That is all it takes to work in
`crawlroad.toml`, in `crawl.json` and in the report. Add it to the table of
limits of `README.md`.

## A new family

Two new files, `src/checks/<family>.rs` and `src/explanations/<family>.rs`, and
these lines in shared files:

| File | Lines |
|---|---|
| `src/checks/mod.rs` | `pub(crate) mod <family>;` and `<family>::FAMILY,` in `FAMILIES` |
| `src/explanations/mod.rs` | `pub(crate) mod <family>;` |
| `src/detail.rs` | if it has a `Finding`: its name in the `use`, a variant of `Detail` and its line in `Detail::parts` |

When two branches add a family each, git may ask about these lines: keep both.

## Data the crawler does not record yet

`checks` only looks at what `crawler` wrote down. New data is a field in
`src/model.rs`, filled in `src/parse.rs` (the HTML) or `src/crawler.rs` (the
answer of the server). It comes out in `crawl.json`, a public format: note it in
`CHANGELOG.md`.
