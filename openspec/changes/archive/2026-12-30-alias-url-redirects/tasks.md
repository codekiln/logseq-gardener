## 1. Publisher

- [x] 1.1 Add `alias_redirects` to `crates/logseq-gardener-sdk/src/site/old_urls.rs`, skipping each case the requirement lists, and have `plan` write its redirects after the `:lsg/redirects` entries without replacing a generated file or another redirect
- [x] 1.2 Pass the published pages' authored aliases and every published route from `crates/logseq-gardener-sdk/src/site/mod.rs`, with readable URLs only

## 2. Tests

- [x] 2.1 Unit tests in `old_urls.rs` for one page, two pages, a taken URL, letter case, folder spelling, reserved names and a listed redirect that wins
- [x] 2.2 A `tests/publish.rs` CLI test for a renamed page, a shared alias, an alias that is a page and an alias of a `public:: false` page

## 3. Docs site

- [x] 3.1 Confirm `.mise/tasks/docs/site` passes `--redirect-old-urls`, and check with `mise run docs:site` that an aliased docs page's alias URL redirects
