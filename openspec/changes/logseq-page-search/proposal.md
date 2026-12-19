## Why

When codekiln typed `[[mise file task` in LazyVim, the menu listed the alias `mise File Tasks` below worse matches, while Logseq 0.10.15's `[[` menu lists it first ([Issue #1204 · LazyVim completion lists an alias typed in another letter case below worse matches](https://github.com/codekiln/logseq-gardener/issues/1204)). lsg ranked page names with its own rules, close to Logseq's but not the same. Then the editor ranked the list again by how well each name matched the typed text, and moved names away from the server's order. codekiln asked for page search that gives Logseq's results in Logseq's order, as fast as possible, and built on the search index the published site shares, so both rank alike. lsg now runs a port of Logseq's own page search, the Fuse.js search with Logseq's settings, in completion, `lsg search` and the published site. Completion runs the port over its own list of names, because Logseq's `[[` menu offers pages the published site keeps private, so completion shares the site's search code and keeps a separate index, which falls short of the single index codekiln asked for. A port was weighed against tuning lsg's rules: only a port can be checked against Logseq name by name. The design's Context gives the measurements and the sources.

## What Changes

- Page search is a port of Logseq 0.10.15's `page-search`: the same normalization, the same Fuse.js 6.4.6 Bitap scoring and settings, and the same 100-name limit, in Rust and in the published site's browser engine. Names with equal scores keep the order of Logseq's own index, so a list cut at 100 names keeps the names the app keeps.
- Completion after `[[`, `#`, `#[[` and a page-valued property orders names as Logseq's `[[` menu does: a name equal to the typed text first, then names that start with it before the rest, each group shortest first. Typing nothing offers no page names, as Logseq's menu shows none.
- Every completion item's `filterText` is the typed text, and every completion list is incomplete, so an editor that ranks or filters again keeps the server's order and asks again on the next keystroke.
- A name ending in `/` lists that namespace page first, as Logseq does, instead of the pages beneath it.
- The published site's page search and `lsg search` list an alias as its own row, as Logseq's search dialog does.
- The language server keeps the list of page names between keystrokes and builds it when a buffer opens or closes.
- New checks: `mise run nvim:lazyvim-check` types in a headless LazyVim and fails when blink.cmp's menu shows names in a different order from lsg's; the Rust and browser tests fail when either port finds different names from the real Fuse.js, as `mise run search:page-fixture` recorded them; and CI fails when a completion request after a keystroke takes longer than its time budget.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: completion items carry the typed text as `filterText`, every list is incomplete, `lsg.pageNames` follows the new order, and `mise run nvim:lazyvim-check` checks the order blink.cmp shows.
- `garden-index`: page name candidates come from Logseq's page search in its `[[` menu order.
- `garden-search-index`: one page search, a port of Logseq's, shared by completion, the CLI and the browser engine, checked against Fuse.js.
- `static-search-contract`: page results are Logseq's search dialog results, with an alias as its own row.

## Impact

- `crates/logseq-gardener-sdk`: a new `page_search` module, completion candidates, the search index and the browser engine.
- `crates/logseq-gardener-lsp`: completion items, and building the name list on open and close.
- New tests and tasks: `mise run search:page-fixture`, `mise run lsp:typing`, and a case in `mise run nvim:lazyvim-check`.
- Third-party notices for the Fuse.js port (Apache-2.0) and the accent table from remove-accents (MIT).

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
