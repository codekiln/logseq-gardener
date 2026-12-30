## Why

With readable URLs, a page renamed in the docs graph keeps its old name as an `alias::`, and Logseq links and search still find it, but the old URL returns 404. [Issue #1154 · Redirect a page's alias URLs to the page in a site with readable URLs](https://github.com/codekiln/logseq-gardener/issues/1154) asks the publisher to keep those URLs working without listing each old name in `:lsg/redirects` by hand.

## What Changes

- With readable URLs and `--redirect-old-urls`, `lsg publish` writes a redirect at the readable URL of each `alias::` name that names one published page.
- An alias gets no redirect when it names more than one page, when a published page or a file the build writes already holds its URL, or when an entry in `:lsg/redirects` already redirects from it.
- The docs site already passes `--redirect-old-urls`, so its alias URLs, such as `Logseq/Graph/`, start working with the next release.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `old-page-url-redirects`: adds a requirement for redirects from alias URLs.

## Impact

- `crates/logseq-gardener-sdk/src/site/old_urls.rs` plans the alias redirects; `crates/logseq-gardener-sdk/src/site/mod.rs` passes it the published pages' aliases.
- Sites published without `--redirect-old-urls` do not change.
