## Context

Logseq 0.10.15 zooms by opening the block as its own route: `zoom-in!` redirects to the block's page, and `zoom-out!` redirects to the parent block, or to the page when the parent is the page, keeping the cursor on the same block ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1188-L1220), [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L349-L353)). The zoomed view shows the block with its children, below a breadcrumb of the page and the block's parents.

In Neovim, a page of a Logseq graph folds with the server's folding ranges through `vim.lsp.foldexpr()`, and `lua/lsg/fold.lua` writes `collapsed::` when a fold key closes or opens a block. Neovim can hide whole lines only with folds.

## Goals / Non-Goals

**Goals:**

- Show one block and its children in a window, and step out one level at a time, as Logseq does.
- Keep editing, undo, completion and the fold keys working inside the zoom.

**Non-Goals:**

- Zooming in from a block reference in one key. `gd` opens the block's page with the cursor on the block, and `\z` then zooms.
- Opening the block in a split, which [Issue #1323 · Open the page or block under the cursor in a split, as Logseq's Shift-click opens it in the right sidebar](https://github.com/codekiln/logseq-gardener/issues/1323) covers.

## Decisions

### The zoom folds away the lines around the block in the page's own window

The zoom gives the window its own `foldexpr`: one fold for the lines above the block, one for the block, one for the lines below it, and the server's folds inside the block, each as many levels shallower as the block is deep. The fold above shows the page's title and the block's parents, from `foldtext`.

The alternative was a separate buffer holding the block's lines, written back to the page on save, as Emacs's narrowing or the NrrwRgn plugin does. That buffer would be a second copy of the text: `lsg lsp` would not attach to it, undo would split between two buffers, and every write-back would risk overwriting an edit made to the page meanwhile. Folds in the page's own buffer keep one copy of the text, so every edit is already in the page.

The zoom belongs to the window, as Logseq's zoom belongs to the route, so a split can show the whole page beside the zoomed block.

### `\z` and `\Z`, with `:Lsg zoom` and `:Lsg zoom out`

Vim has no key that zooms into part of a buffer, so `Turn a Logseq feature into idiomatic LazyVim` asks for a `<localleader>` key and a `:Lsg` subcommand. `z` stands for zoom, and Vim's own fold keys start with `z`, so the key sits beside `zc` and `zo` in a learner's memory. The capital steps back out, as `N` reverses `n`. LazyVim and its Markdown extra map neither key.

### The fold keys skip the lines outside the zoom and the zoomed block itself

`fold.lua` writes `collapsed:: true` on a block whose fold closes. The fold below a zoomed block can start on a block with children, so the fold keys skip every block outside the zoom, and close the outside folds again after a key such as `zR` opens them. A click in the fold column writes `collapsed::` through the same code as the keys, so a click on a fold outside the zoom writes nothing and the zoom closes that fold again. They also skip the zoomed block: Logseq shows a zoomed block's children even when it writes `collapsed:: true`, and folding it there changes only what the window shows ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2774-L2836)).

## Risks / Trade-offs

- [Zooming builds the window's folds again, which forgets any fold that disagrees with the page's `collapsed::` lines] → After the rebuild, the zoom closes each block that has `collapsed:: true`, so the folds match the page, as they do when the page opens.
- [The fold above the block shows the title from the page's `title::` line or its file name, and a journal's date as `2026-11-26`, where Logseq shows the journal's title in the graph's date format] → The plugin reads no `config.edn` setting. A journal's date is still clear, and the server could later answer with the page's title if the difference matters.

## Open Questions

None.
