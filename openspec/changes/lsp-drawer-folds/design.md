## Context

`lsg lsp` answers `textDocument/foldingRange` with one range per block that spans more than one line and one for page properties, built from the block tree of the open buffer's text or the indexed file. A block that writes `collapsed:: true` has the kind `region`, and the settings in `lsg/How To/Edit a Garden in Neovim` call `vim.lsp.foldclose("region")` when a page opens, so Neovim closes those blocks as Logseq does. A drawer such as `:LOGBOOK:` … `:END:` sits inside its block's range and has no range of its own.

Logseq 0.10.15 [draws each drawer](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L3199-L3210) with `ui/foldable` and `:default-collapsed? true`: the reader sees the `:NAME:` line and opens the rest with a click. Since [PR #870 — dim Logseq drawers such as :LOGBOOK:](https://github.com/codekiln/logseq-gardener/pull/870), `IndexedDocument::drawers` holds the span of every drawer the parser reads, from the `:NAME:` line through the end of `:END:`.

## Goals / Non-Goals

**Goals:**

- `zc` on a drawer's opening line in Neovim folds the drawer and leaves the rest of the block open.
- A page opens in Neovim with each drawer closed, as Logseq shows it, with no change to codekiln's configuration.

**Non-Goals:**

- Hiding a logbook Logseq does not draw, such as one in a block without a `SCHEDULED:` or `DEADLINE:` date. It folds like any other drawer.

## Decisions

### Read the drawers from the index

The server applies each `textDocument/didChange` to the index before it answers a later request, so the indexed document of an open buffer holds the buffer's text and its drawers. The folding handler uses the document's drawers when the document's text is the text it folds, and answers only block ranges otherwise. A drawer's range ends at its `:END:` line: the span's trailing line break is left out, so the fold does not reach the next block's bullet.

### Give a drawer the kind `region`

`region` already means "Logseq shows this collapsed" for a block that writes `collapsed:: true`, and the documented Neovim settings close every `region` when a page opens. A drawer's range takes the same kind, so drawers start closed in Neovim as in Logseq, and `zo` opens one.

### Sort the ranges by start line

Drawer ranges come after the block ranges in the order the handler collects them. The handler sorts the answer by start line, a stable sort that keeps a block ahead of a drawer inside it.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden where `pages/Notes.md` holds `- TODO Pick [[Pear]]` with a `SCHEDULED:` date and a `:LOGBOOK:` drawer of one `CLOCK:` line, then `- Wash [[Pear]]` with a nested block holding a `:notes:` drawer, then `- Last`:

- When the page opened, the `:LOGBOOK:` drawer and the `:notes:` drawer were closed folds, each from its opening line to its `:END:`, and every block line outside them was open.
- `vim.lsp.foldtext()` gave `:LOGBOOK:` for the closed logbook. codekiln's configuration sets `foldtext` to an empty string, so Neovim shows the `:LOGBOOK:` line itself.
- `zc` on `- TODO Pick [[Pear]]` closed the block from its bullet through `:END:`.
- The installed v0.0.83 left both drawers open, with no fold of their own.

On the encode garden, `Person/codekiln/GitHub/alits`, the largest page with a logbook, answers with 115 ranges in place of 101, its 14 logbooks among them. 50 requests took 0.72 ms at the median and 0.84 ms at the 95th percentile, against 0.67 ms and 0.79 ms for the v0.0.91 release. The largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton`, holds no drawer: 3.41 ms at the median and 3.85 ms at the 95th percentile with 556 ranges, against 3.38 ms and 4.04 ms for v0.0.91.

## Risks / Trade-offs

- [A drawer starts closed in Neovim, so its `CLOCK:` lines are out of sight while editing] → Logseq hides them the same way, and `zo` opens the drawer. A configuration without `vim.lsp.foldclose("region")` leaves drawers open.

## Resolved Questions

### 1 - Should a drawer start closed in Neovim?

Yes. Logseq shows every drawer folded by default, and the `region` kind lets the documented settings close drawers with the blocks that write `collapsed:: true`.

## Open Questions

None.
