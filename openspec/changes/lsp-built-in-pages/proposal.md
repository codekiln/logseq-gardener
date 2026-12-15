## Why

`mise run parity:pages` found that `[[` completion leaves out pages Logseq creates in every graph, such as `TODO`, `WAITING` and `A` ([Issue #1030](https://github.com/codekiln/logseq-gardener/issues/1030)). Logseq's own `[[` menu offers them: in the Logseq 0.10.15 desktop app, driven headless with Playwright on its demo graph, `[[WAIT` offers `WAIT` and `WAITING`, `[[TOD` offers `TODO`, and `[[Favo`, `[[Conte` and `[[card` offer `Favorites`, `Contents` and `card`, with nothing linking to them.

## What Changes

- `[[`, `#` and `tags::` completion offer each page Logseq creates in every graph, in Logseq's spelling, with the `detail` `built-in page`, unless a page file has the same name.
- `lsg lsp --help`, `lsg/Ref/Command Line` and `lsg/How To/Edit a Garden in Neovim` describe them.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion offers Logseq's built-in pages.

## Impact

- `crates/logseq-gardener-sdk`: `page_names::built_in_page_titles`, `CandidateKind::BuiltIn`.
- `crates/logseq-gardener-lsp`: the completion item's kind and detail.
- Docs pages and the docs journal.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)
