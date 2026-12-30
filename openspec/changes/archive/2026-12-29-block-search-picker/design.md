## Context

The `((` menu already searches every block's text: each indexed bullet keeps `searched`, its lines without the dash and the properties Logseq hides, normalized, and `block_candidates` matches typed words against it ([PR #1644 · search all of a block's text in the (( menu](https://github.com/codekiln/logseq-gardener/pull/1644)). Logseq 0.10.15's search box asks for 100 blocks and shows the current page's matches in a "Current page" group above "Blocks" (`load-results :blocks` and the group order in [`cmdk.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs#L275-L311)).

## Goals / Non-Goals

**Goals:**

- Find the blocks Logseq's search box finds, with the same words, in a LazyVim picker.
- Keep a search fast enough to run on each keystroke in a large garden.

**Non-Goals:**

- Logseq's fallback to whole-page content when no block matches, and its pages, commands and files groups: `<Space>sS`, `<Space>sk` and `<Space>ff` already cover those.

## Decisions

- **One index.** `search_blocks` reuses the bullets' `searched` text and the `((` menu's word matching and score, through a shared `BlockQuery`, so the two searches find the same blocks. A second index would cost memory and could drift from the menu.
- **The server searches; the picker is live.** The picker sends the typed text to `lsg.searchBlocks` on each change instead of loading every block into Neovim and matching there, which on logseq-encode-garden would move tens of thousands of blocks across the connection. On a copy of logseq-encode-garden, a search of two words takes about 10 ms and a single letter about 120 ms.
- **Text first in a row.** Logseq draws the breadcrumb on a line above the block. A picker row has one line, and long namespace titles pushed the block's text out of sight when tried on logseq-encode-garden, so each row shows the block's text with the typed words highlighted, then the page and parents in parentheses, each parent cut to 32 characters.
- **`<localleader>k`, `:Lsg blocks`.** `k` recalls Logseq's own `mod+k`. LazyVim and `lsg` map nothing at `\k`; `\/` stays the namespace search and `<Space>/` the grep.

## Risks / Trade-offs

- A one-letter query scans every block, and snacks.nvim runs the search on almost every keystroke while `lsg lsp` answers one request at a time → the picker waits a moment after each keystroke and sends nothing for text already typed past, so stale searches don't delay the one the reader wants.
