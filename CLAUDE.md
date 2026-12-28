# Crawlroad: rules for the sessions

SEO crawler in Rust, open source (MIT): a command line program, and an
application in the browser of the same computer (`crawlroad ui`).
The phased plan is in `docs/PLAN.md`. Read it before you start.

## Your brief

- You do **one block** of the plan, the one the brief names. Its scope and its
  "done when" are in `docs/PLAN.md`.
- What you notice outside the block you do not fix: you note it in the
  description of the pull request.
- The control session changes `docs/PLAN.md` and this file, not you.

## Language

- Everything in the repository is in English: code, comments, documentation,
  commits and pull requests.
- The program's messages are in English. The summary, the report and the
  explanations of the rules also have a Spanish version (`--lang es`): a new
  text goes in both languages.
- With Iván, speak Spanish.

## Before calling something finished

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

If you touch `app/` or `src/report/assets/`, also in `app/`: `npm ci` the first
time, `npm run lint`, `npm test` and `npm run build`. What it builds is committed,
in `src/server/page/`.

And a real run: `cargo run --release -- https://ivanchesa.com`.
It is the only real site to test against; for everything else there is the
local site in `tests/crawl.rs`. Say in your report what you have checked and
what you have not.

## Git

- One branch per block (`phase-3-hreflang`) and one pull request. Never
  directly on `main`.
- You do not merge, tag versions or publish on crates.io: that needs Iván's
  approval, and the control session coordinates it.

## Architecture

Three stages, each in its own module:

- `crawler` records what is there (`model::Page`, `model::Edge`). It does not
  judge.
- `checks` decides what is wrong. The rules are in families, one file each,
  with their explanations in `src/explanations/`. How to add one is in
  `docs/ADDING-RULES.md`.
- `report` shows it and saves it.

These are a public interface and do not change without noting it: the rule
codes (`broken-page`…), the CSV columns, the structure of `crawl.json` and the
exit codes (0, 1 with `--fail-on`, 2 if the program fails).

## Dependencies

- Iván's computer has no C compiler. Do not add anything that compiles C:
  `ring`, `aws-lc-rs`, `openssl`, `zstd`, SQLite bundled in the dependency,
  etc. If there is no pure Rust alternative, stop and ask.
- TLS: `native-tls` on Windows and `rustls` elsewhere. `Cargo.toml` is like
  that on purpose.
- Licences compatible with MIT.
- If `cargo` is not found in the terminal:
  `export PATH="$USERPROFILE/.cargo/bin:$PATH"`.

## What this project does not do

- It does not leave the user's computer: no server of ours, no accounts, no
  telemetry, no sending results anywhere. It only connects to the site being
  crawled and to services the user turns on with their own key.
- It does not copy code, interface or texts from Screaming Frog or any other
  tool. Same needs, own solution.
- It does not get around blocks: no solving CAPTCHAs, faking browser
  fingerprints or rotating IP addresses.
- It obeys robots.txt by default and identifies itself in the User-Agent.

## Design

- Use the design, accessibility and data visualisation skills, and say in your
  report which ones you used.
- Start from a concrete idea tied to the content. No generic template (white
  background, blue, Inter, identical cards).
- Mockup first; Iván chooses; then it is coded.
- The HTML report is a single file with no external resources: it has to open
  offline.
- Keyboard, phone, dark mode and reduced motion are part of "finished".
