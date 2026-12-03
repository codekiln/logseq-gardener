## Context

Logseq 0.10.15 draws the clock summary with [`clock-summary-cp` in `components/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2242), to the right of the block's title. It draws one only while [`enable-timetracking?` in `state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L599) is on and the block's marker is `TODO`, `LATER` or `DONE`. A `DOING` or `NOW` block shows a running timer in its place.

[`clock-summary` in `util/clock.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/clock.cljs#L95) reads the block's `:LOGBOOK:` drawer, splits each `CLOCK:` line at `=>`, and adds the hours, minutes and seconds after it. A total under a minute reads `45s`. A longer total goes through Closure's duration format, which writes `2 hours 15 minutes`, and Logseq shortens the words with regular expressions to `2h15m`. The tooltip lists the latest 10 lines, newest first.

`lsg lsp` already answers `textDocument/inlayHint` with the text of a referenced block after each block reference, and codekiln's Neovim shows those hints in a garden.

## Goals / Non-Goals

**Goals:**

- A task block in Neovim shows the time its logbook records, where Logseq shows it.

**Non-Goals:**

- Show a running timer after a `DOING` or `NOW` block. A hint changes only when the document changes, so a timer would need its own refresh.

## Decisions

### The summary is an inlay hint at the end of the first line

Logseq draws the summary at the right of the block's title. The end of the first line is the closest place an inlay hint can go. When the line also ends with a block reference, the reference's hint comes first, so the text after the reference still reads as the referenced block.

### The total always uses the short form

Logseq's regular expressions miss a unit that ends the duration without a space after it, so it shows `1 hour` for one hour and `2d3 hours` for two days and three hours, beside `2h15m` for others. The summary writes every part short: `1h`, `2d3h`, `2h15m`. Under a minute it writes seconds, as Logseq does.

### Only finished lines count

Logseq's sum reads an open line as zero. The index reads a duration only after `=>` and skips other lines, so the total is the same and the tooltip lists only lines that add to it.

### The index reads the logbook on request

The summaries come from the document's text each time Neovim asks, as the task commands read it. A document without `:LOGBOOK:` returns at once. A summary depends only on its own document, so a change elsewhere in the garden needs no `workspace/inlayHint/refresh`.

## What Neovim showed

In headless Neovim with codekiln's LazyVim configuration and a release build of this branch, on a copy of the LSP fixture garden with a page of two tasks, `vim.lsp.inlay_hint.get()` held `An apple is red or green.` and then `1h20m` at the end of `- DONE Prune the pear tree ((66f1a2b0-0000-4000-8000-000000000001))`, the second with both `CLOCK:` lines as its tooltip, and nothing for `- DOING Rake leaves`. After the script changed that line to `- DONE Rake leaves`, Neovim held a third hint, `10m`, 4 ms later. The dotfiles need no change.

On a garden that links the encode garden's pages and journals with time tracking on, 20 requests for the inlay hints of each of its five largest pages took 0.05 ms or less at the median, since none holds a logbook. With a `DONE` block and its logbook added to the end of each page in an unsaved buffer, the largest page, 277 KB, took 3.2 ms at the median and 3.8 ms at the 95th percentile.

## Risks / Trade-offs

- [A setting change to `:feature/enable-timetracking?` shows or hides the summaries only when Neovim next asks for hints] → Neovim asks again after each edit of the buffer.
- [Neovim 0.12 shows no inlay hint tooltip] → The label carries the total, which is what Logseq shows without a hover.

## Resolved Questions

### 1 - Which blocks get a summary?

`TODO`, `LATER` and `DONE` blocks, the markers `clock-summary-cp` checks, while the garden tracks time.

### 2 - Does a summary of no time show?

No. Logseq checks for `0m` but writes `0s` for a total of no time, so it shows `0s`. The summary leaves that block out, because a hint of no time gives the reader no information.
