## Why

Issue #91 asked the published Hierarchy section to list only pages with a file. That was based on the belief that Logseq's app does the same. On 2026-12-15 codekiln checked the Logseq app after a `git pull` and saw every namespace level listed, as Logseq 0.10.15's source and its own export show. codekiln decided that `lsg` defaults to Logseq's rows, and keeps #91's rows as a setting for gardens that prefer them ([#1063](https://github.com/codekiln/logseq-gardener/issues/1063)).

## What Changes

- New key `:lsg/hierarchy-rows` in a garden's `logseq/config.edn`: `:logseq` (default) or `:with-files`. Any other value gives a diagnostic and uses `:logseq`.
- With `:logseq`, the published Hierarchy section lists every namespace page under a page, including generated levels and published pages that only links name. **BREAKING** for gardens that relied on #91's rows; they add `:with-files`.
- With `:with-files`, the section keeps #91's rows.
- The page hover's Hierarchy list follows the same setting.
- The lsg docs site opts in to `:with-files`.
- Docs: Publish Options, Published Pages, the Hierarchy compatibility page with the dated observations, the Neovim guide, and the parity doc's gap list.

## Capabilities

### New Capabilities

### Modified Capabilities

- `published-namespace-hierarchy`: the rows follow `:lsg/hierarchy-rows`, defaulting to Logseq's rows.
- `language-server`: the hover's Hierarchy list follows the same setting.

## Impact

`garden_settings.rs`, `site/hierarchy.rs`, `site/mod.rs`, `index/hover.rs`, their tests, and the docs listed above. codekiln's encode garden and gitpa opt in to `:with-files` in their own repos.
