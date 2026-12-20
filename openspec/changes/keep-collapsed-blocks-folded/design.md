## Context

The plugin folds a Logseq page with `vim.lsp.foldexpr()`. The server gives the kind `region` to each block that writes `collapsed:: true`, and after the server's first folding answer the plugin called `vim.lsp.foldclose("region")` once. codekiln's LazyVim reported in [Issue #1345](https://github.com/codekiln/logseq-gardener/issues/1345) showed `collapsed:: true` under a block whose children were on screen.

Reproducing it with a copy of codekiln's Neovim config, on a copy of their journal in a scratch Logseq graph, in a Neovim with a screen, found three causes:

- **On open.** The plugin called `vim.lsp.foldclose()` on the first folding answer, before Neovim had made its fold state for the buffer. Neovim makes that state on the first evaluation of `vim.lsp.foldexpr()`, so the call closed nothing.
- **After Neovim reads the file again.** codekiln's config saves the page, and agents save today's journal all day. `:checktime` then reads the file again. That opens every fold, and it runs `FileType` again, where LazyVim's Tree-sitter plugin sets `foldexpr` to `v:lua.LazyVim.treesitter.foldexpr()`. The plugin set its fold options only on attach and on `BufWinEnter`, which a reread does not fire. From then on the page folded by Markdown headings, and the `collapsed:: true` line the fold key had written stayed in the file with the block open. This is what the screenshot in the issue shows.
- **On every `BufWinEnter`.** The plugin set `foldlevel` to 99, which opens every fold. Going back to a page in the same window lost the folds the reader had set.

`mise run nvim:lazyvim-check` missed all of this. It installs no Tree-sitter parsers, so LazyVim never sets its `foldexpr` there.

Logseq 0.10.15 reads `collapsed:: true` into the block's `:block/collapsed?` each time it parses the file ([graph_parser/block.cljs#L587-L591](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L587-L591)). It draws no children for a collapsed block ([components/block.cljs#L1706-L1714](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1706-L1714), with `collapsed?` taken from the block at [#L2832-L2838](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2832-L2838)). So the page shows the block folded every time it opens, and again after the file changes on disk.

This change does not decide which pages `lsg` knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

## Goals / Non-Goals

**Goals:**

- Fold each block that writes `collapsed:: true` when a page opens, after Neovim reads the page again, and in a window that shows the page for the first time.
- Keep folding by block after a reread, in LazyVim as it is shipped.
- Keep a reader's folds when they come back to a page in the same window.

**Non-Goals:**

- Change what `zA` and `zC` close. Neovim's `zA` on an open fold closes every fold around the cursor, the enclosing blocks included, and the plugin writes `collapsed:: true` on the outermost one, as before.
- Watch clicks in the fold column, which still write nothing.

## Decisions

### Close the collapsed blocks once Neovim's fold state matches the text

The plugin keeps a list of windows that still have to close their collapsed blocks. A window joins the list when the client attaches, when Neovim reads the file again (`BufReadPost`), and when the window shows the buffer for the first time (`BufWinEnter`). After each folding answer for the buffer's current version, the plugin calls `vim.lsp.foldclose("region", win)` for each waiting window where `vim.lsp.foldexpr()` already returns a fold. A window leaves the list only after that call.

`vim.lsp.foldexpr()` itself is the test, not `foldlevel()`. Neovim drops its fold state whenever `foldexpr` changes, and a reread sets the buffer's version back to 0. In both cases the window can still show old fold levels while `vim.lsp.foldclose()` would do nothing.

Rejected: closing on a timer after attach. It guesses at timing, and a slow server would still lose.

### Set the fold options again on `FileType`

The plugin's autocommand that sets the fold options also runs on `FileType` for the buffer. It is created after LazyVim's, so it runs after LazyVim's and puts back `vim.lsp.foldexpr()`. Each fold option is set only when its value differs, because setting one builds the window's folds again. `foldlevel` is set to 99 only the first time a window shows the buffer, so `zM` and `zR` keep working and coming back to a page keeps its folds.

Rejected: turning off LazyVim's Tree-sitter folds for Markdown. That would change Markdown outside a Logseq graph, and needs a setting in the reader's config.

### Attach again without doubling the autocommands

The client attaches again to the same buffer when Neovim reads the file again. Each attach used to add a second set of the buffer's fold autocommands, and the second answer tracker erased the first one's record. Before it creates them, the plugin now clears the buffer's `BufWinEnter`, `FileType`, `BufReadPost` and `LspRequest` autocommands in the `lsg` group.

### Check it the way LazyVim runs with a parser

`mise run nvim:lazyvim-check` adds a `FileType` autocommand that sets `foldexpr` as LazyVim's Tree-sitter plugin does when a Markdown parser is installed. The check opens a page with a collapsed block, saves the page from outside Neovim, runs `:checktime`, and fails unless the window still folds with `vim.lsp.foldexpr()` and the block is folded. It fails without this fix.

The check does not catch the bug on open. In headless Neovim, `foldclosed()` evaluates `foldexpr`, so the fold state exists in time. A check with a screen showed that bug and showed the fix.

## Risks / Trade-offs

- [After a reread, a block the reader opened with a click in the fold column folds again, because its `collapsed:: true` is still in the file] → This is what Logseq shows. The fold keys remove the line when they open a block.
- [A page with no folds keeps its windows on the waiting list] → The list is checked only after a folding answer, and a page with no folds has no collapsed block to close.
