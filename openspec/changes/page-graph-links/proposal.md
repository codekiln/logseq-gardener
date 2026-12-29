## Why

Logseq Desktop 0.10.15's right sidebar has a Page graph panel that shows the current page, the pages it links to and the pages that link to it, with a switch for journals ([`right_sidebar.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/right_sidebar.cljs#L442-L449), [`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L876-L889)). In Neovim with `lsg`, `gr` lists the places that link to a page, but nothing lists the pages a page links to, so a reader can't move from a page to its neighbours the way the panel lets them. [Issue #1415 · List the pages linked to and from a page, as Logseq's page graph shows them](https://github.com/codekiln/logseq-gardener/issues/1415) tracks the gap.

## What Changes

- `lsg lsp` answers a new command, `lsg.pageGraph`, with the pages in a page's page graph, as Logseq's `build-page-graph` picks them, and says for each one whether the page links to it, whether it links to the page, and whether it is one of the page's tags.
- The Neovim plugin adds `:Lsg graph`, on `\g`, which lists those pages in a picker marked with their direction and opens the one picked. `:Lsg graph journals`, on `\G`, adds the journals that link to the page, as Logseq's Show Journals switch does.
- The drawn graph stays in the browser: `\v` previews the page, and the preview's right sidebar already has the Page graph button.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds the `lsg.pageGraph` command.
- `neovim-plugin`: adds `:Lsg graph` and its keys.

## Impact

- `crates/logseq-gardener-sdk`: `GraphIndex` answers a page's links with their directions; `GardenIndex` keeps a reference index for the graph between requests.
- `crates/logseq-gardener-lsp`: the new command.
- `lua/lsg`: the command, the keys, help in `doc/lsg.txt`.
- Docs: the Right Sidebar audit row, the links lesson of the book and the Neovim cheat sheet.
