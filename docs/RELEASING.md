# Publishing a version

The example uses 0.2.0. What the CI does is in
`.github/workflows/release.yml`.

| Step | Who |
|---|---|
| 1. Prepare the version in a pull request | a working session |
| 2. Merge | the control session, with Iván's approval |
| 3. Push the tag | Iván, or the control session with Iván's approval |
| 4. Build and create the version on GitHub | the CI, on its own |
| 5. Check it | Iván or the control session |
| 6. Publish on crates.io | Iván: the account and the token are Iván's |

## 1. Prepare the version

On a branch, with a pull request:

1. `Cargo.toml`: `version = "0.2.0"`.
2. `cargo check`, so that `Cargo.lock` picks up the new number.
3. `CHANGELOG.md`: what is under "Unreleased" moves to a section
   `## [0.2.0] - YYYY-MM-DD`. That section will be the text of the version on
   GitHub. At the end of the file, its link:
   `[0.2.0]: https://github.com/IvanChesa/crawlroad/releases/tag/v0.2.0`.
4. `cargo publish --dry-run` finishes without errors.

Because `Cargo.toml` changes, the CI of the pull request also builds the five
executables, without creating any version. They stay in the run of the
"Release" workflow, in the `release-files` artifact.

## 2. Merge

With the CI green and Iván's approval.

## 3. Push the tag

With the CI of `main` green:

```sh
git switch main
git pull
git tag -a v0.2.0 -m "v0.2.0"
git push origin v0.2.0
```

The tag is `v` plus the exact number in `Cargo.toml`. If they do not match, the
CI stops before building.

A tag with a hyphen (`v0.2.0-rc.1`, with `version = "0.2.0-rc.1"`) creates a
pre-release, which is not shown as the latest version.

## 4. What the CI does

1. It checks that the tag, `Cargo.toml` and `CHANGELOG.md` say the same, and
   that the crates.io package builds.
2. It builds for Windows (x64), macOS (Intel and Apple silicon) and Linux (x64
   and arm64).
3. It packages each executable with `README.md`, `LICENSE`, `OFL.txt` (the
   licence of the typefaces), `licences.txt` (the ones of what the application
   is built with) and the file that opens the application with a double click,
   from `packaging/`: `Open Crawlroad.cmd`, `.command` or `.sh`.
4. It tests what it packaged, on each system: the program starts, says the
   right version and reads a page of https://ivanchesa.com. Then it opens the
   application as a double click does, sees that it opens the browser, crawls a
   local site in it, opens the folder of the crawls, and closes it
   (`app/e2e/package.spec.ts`).
5. It computes the checksums and saves them in `SHA256SUMS`.
6. It creates the version on GitHub Releases, already public, with the six
   files.

If something fails before step 6, nothing is created.

## 5. Check it

At https://github.com/IvanChesa/crawlroad/releases: the six files are there and
the text is the one in `CHANGELOG.md`. Download the Windows one with a browser,
extract it, and open `Open Crawlroad.cmd` with a double click: the CI cannot
see the warning of an unsigned file, and it has to be the one that the README
says.

## 6. Publish on crates.io

Last, because it **cannot be undone**: a published version can be withdrawn
(`cargo yank`), but not deleted or uploaded again with the same number.

Only the first time: sign in at https://crates.io with the GitHub account,
confirm the email address and create a token at
https://crates.io/settings/tokens with the `publish-new` and `publish-update`
scopes. Then run `cargo login` and paste the token when it asks for it. The
token is never written in a file of the repository or in a chat.

From the code of the tag and with no pending changes:

```sh
git switch --detach v0.2.0
cargo publish --dry-run
cargo publish
git switch main
```

## If something goes wrong

- **The CI failed because of something temporary** (the network, a server): in
  the run, "Re-run failed jobs".
- **The code has to change and the version was not created**: delete the tag
  (`git push origin --delete v0.2.0` and `git tag -d v0.2.0`), fix it in a pull
  request and tag again.
- **The version is already public and it is wrong**: it is not replaced. Fix it
  and publish the next one (0.2.1). If it is on crates.io,
  `cargo yank --version 0.2.0`.
