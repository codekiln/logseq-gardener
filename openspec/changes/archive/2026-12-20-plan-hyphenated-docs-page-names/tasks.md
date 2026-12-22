## 1. Plan

- [x] 1.1 codekiln answers the open question in `design.md`: journal titles use `yyyy-MM-dd`
- [x] 1.2 codekiln reviews this change. The plan merged without that review, because codekiln gives feedback on merged work, as they set out on 2026-12-19 in [Standing priorities for work on lsg](https://github.com/codekiln/logseq-gardener/blob/main/.rulesync/rules/priorities.md). Their feedback on the plan goes in a new issue.
- [x] 1.3 Open a sub-issue of [Issue #1062 · Rename the docs site's pages to hyphenated names, so each URL matches its page name](https://github.com/codekiln/logseq-gardener/issues/1062) for each pull request, each linking this change: [Issue #1207 · Add lsg rename, so a page and its links can be renamed from the command line](https://github.com/codekiln/logseq-gardener/issues/1207), [Issue #1208 · Report page names that are not URL-safe from lsg publish, so CI rejects them](https://github.com/codekiln/logseq-gardener/issues/1208), [Issue #1209 · Redirect old page names listed in config.edn, so renamed pages keep their old URLs](https://github.com/codekiln/logseq-gardener/issues/1209) and [Issue #1210 · Point the encode garden's links at the hyphenated docs URLs](https://github.com/codekiln/logseq-gardener/issues/1210)

## 2. `lsg rename`

- [x] 2.1 Add the `rename` command with `--graph`, `--dry-run` and `--format json`, applying the plan of `GardenIndex::rename_page` to disk, with help text and a section on the command-line reference page
- [x] 2.2 Test the fixture rename, a namespace parent with no file, a refusal and a dry run in `tests/`
- [x] 2.3 Rewrite `:lsg/redirects` targets that name the renamed page or a page under its namespace, with a test that renames a page a second time
- [x] 2.4 Check whether Logseq 0.10.15's `rename!` updates `:favorites`; if it does, make the rename plan update `:favorites`, otherwise record the answer in the design

## 3. Publisher check and wider URL-safe rule

- [x] 3.1 Widen `unsafe_parts` and `url_safe_name` to the ASCII characters the readable URL encodes, with the language-server scenarios
- [x] 3.2 Report the URL-safe diagnostic from `lsg publish` when the key is `true`, with a test for each page case in the `local-static-publishing` delta
- [x] 3.3 Run the check on a copy of the docs garden with the key set and confirm it lists the pages in `rename-map.tsv`

## 4. Redirects from old page names

- [x] 4.1 Read `:lsg/redirects` with the other garden settings and refuse a malformed entry before output
- [x] 4.2 Write a redirect at each old name's readable route and accept old names in the `#/page/<name>` script, extending `old_urls.rs`
- [x] 4.3 Describe the key on `lsg/Ref/Publish Options` and in publishing help

## 5. Rename the docs pages ([Issue #1062 · Rename the docs site's pages to hyphenated names, so each URL matches its page name](https://github.com/codekiln/logseq-gardener/issues/1062))

- [x] 5.1 Run `lsg rename` on each namespace parent in `rename-map.tsv`, then on each page under it by the title it has after the parent's rename, and check each file name against the map
- [x] 5.2 Set `:lsg/url-safe-page-names true` and `:lsg/redirects` with every old title and `lsg/How To/Edit a Garden in Neovim`, and remove that alias
- [x] 5.3 Set `:journal/page-title-format "yyyy-MM-dd"`, add each journal's earlier title, such as `Dec 18th, 2026`, to `:lsg/redirects`, and confirm the built site publishes each journal at its `yyyy-MM-dd` URL
- [x] 5.4 Pass `--redirect-old-urls` in `.mise/tasks/docs/site`
- [x] 5.5 Update page names and URLs in `src/help.rs`, `src/docs.rs`, `tests/`, `README.md`, `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md`, `fnox.toml`, `.github/`, `.rulesync/` (then `rulesync generate`), `.mise/tasks/`, `scripts/`, `docs/`, `experiments/`, crate comments, `openspec/specs/` and open changes, leaving `openspec/changes/archive/` as written
- [x] 5.6 Search the repository outside the archive for every old title, file name and `%20` URL and fix what remains
- [x] 5.7 Run `mise run docs:check` and `mise run ci`, open a few old URLs on the built site, and add the docs journal entry

## 6. Links from codekiln's gardens

- [x] 6.1 After the docs rename deploys, update the docs links in the encode garden pages named in the design's section Places that link docs pages by name or URL, following the encode garden's change workflow. Those pages are in the encode garden's own repository, so the work happens there. [Issue #1210 · Point the encode garden's links at the hyphenated docs URLs](https://github.com/codekiln/logseq-gardener/issues/1210) tracks it and is still open.

## 7. Finish

- [x] 7.1 After the docs rename merges, follow `lsg/How-To/Finish-an-OpenSpec-Change-After-Merge` to sync the specs and archive this change
