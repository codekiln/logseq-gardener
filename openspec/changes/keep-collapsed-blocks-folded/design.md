## Context

In [Issue #1345 · Fold keys write collapsed:: but don't fold the block, and pages don't open with collapsed blocks folded](https://github.com/codekiln/logseq-gardener/issues/1345), codekiln's screenshot from LazyVim shows `collapsed:: true` under a block whose children are still on screen. The plugin folds a Logseq page with `vim.lsp.foldexpr()`. The server marks the fold of each block that has a `collapsed:: true` line with the kind `region`, and the plugin called `vim.lsp.foldclose("region")` once, after the server's first folding answer.

The block stayed open at each of these moments, in Neovim running in a terminal with a copy of codekiln's Neovim config and a copy of their journal in a scratch Logseq graph:

- **On open.** The plugin called `vim.lsp.foldclose()` on the first folding answer, before Neovim had made its fold state for the buffer. Neovim makes that state on the first evaluation of `vim.lsp.foldexpr()`, so the call closed nothing.
- **After Neovim reads the file again.** Agents save today's journal all day, and Neovim's `'autoread'` reads the file again after each save. That opens every fold, and it runs `FileType` again, where LazyVim's Tree-sitter plugin sets `foldexpr` to `v:lua.LazyVim.treesitter.foldexpr()`. The plugin set its fold options only on attach and on `BufWinEnter`, which a reread does not fire. From then on the page folded by Markdown headings, and the `collapsed:: true` line the fold key had written stayed in the file with the block open. This is what the screenshot in the issue shows.
- **On every `BufWinEnter`.** The plugin set `foldlevel` to 99, which opens every fold. Going back to a page in the same window lost the folds the reader had set.

`mise run nvim:lazyvim-check` passed with each of these bugs in place. It installs no Tree-sitter parsers, so LazyVim never set Tree-sitter's `foldexpr` there. It runs Neovim headless, where Neovim builds the folds before the plugin closes them. And it never came back to a page in the same window.

Logseq 0.10.15 collapses each block that has a `collapsed:: true` line every time it opens the page, and again after the file changes on disk. It reads the line into the block's `:block/collapsed?` each time it parses the file ([graph_parser/block.cljs#L587-L591](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L587-L591)), and it draws no children for a collapsed block ([components/block.cljs#L1706-L1714](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1706-L1714), with `collapsed?` taken from the block at [#L2832-L2838](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2832-L2838)).

## Goals / Non-Goals

**Goals:**

- Fold each block that has a `collapsed:: true` line when a page opens, after Neovim reads the page again, and in a window that shows the page for the first time.
- Keep folding by block after a reread, in LazyVim with its default settings and a Markdown Tree-sitter parser installed.
- Keep a reader's folds when they come back to a page in the same window.

**Non-Goals:**

- Change what `zA` and `zC` close. Neovim's `zA` on an open fold closes every fold around the cursor, the enclosing blocks included, and the plugin writes `collapsed:: true` on the outermost one, as before.
- Write `collapsed:: true` when someone opens or closes a fold with a click in the fold column. Neovim reports no event for a click there.

## Decisions

### Wait until Neovim builds the server's folds, then close the collapsed blocks

The plugin keeps a list of the windows where it still has to close the collapsed blocks. A window joins the list when the client attaches, when Neovim reads the file again (`BufReadPost`), and when the window shows the buffer for the first time (`BufWinEnter`). After each folding answer for the buffer's current version, the plugin calls `vim.lsp.foldclose("region", win)` for each waiting window where `vim.lsp.foldexpr()` already returns a fold. A window leaves the list only after that call.

To tell whether Neovim has the server's folds, the plugin calls `vim.lsp.foldexpr()` on each line until one returns a fold. `foldlevel()` can't tell: after `foldexpr` changes, or after a reread sets the buffer's version back to 0, the window still shows the old fold levels while `vim.lsp.foldclose()` closes nothing.

Rejected: closing on a timer after attach. No delay fits every machine, and when the server answers after the timer fires, the blocks stay open.

### Set the fold options again on `FileType`

The plugin's autocommand that sets the fold options also runs on `FileType` for the buffer. It is created after LazyVim's, so it runs after LazyVim's and puts back `vim.lsp.foldexpr()`. Each fold option is set only when its value differs, because setting one builds the window's folds again. `foldlevel` is set to 99 only the first time a window shows the buffer, so `zM` and `zR` keep working and coming back to a page keeps its folds.

Rejected: turning off LazyVim's Tree-sitter folds for Markdown. That would change Markdown outside a Logseq graph, and needs a setting in the reader's config.

### Attach again without doubling the autocommands

Each time Neovim reads the file again, it attaches the client again, and each attach added another copy of the buffer's fold autocommands. With two copies, one copy recorded which version of the text a folding answer was for, and the other copy then erased that record, so the plugin never saw folds for the current text and never closed the collapsed blocks. The plugin now clears the buffer's `BufWinEnter`, `FileType`, `BufReadPost` and `LspRequest` autocommands in the `lsg` group before it creates them.

### Test with a stand-in for LazyVim's Tree-sitter fold setting

`mise run nvim:lazyvim-check` adds a `FileType` autocommand that sets `foldexpr` as LazyVim's Tree-sitter plugin does when a Markdown parser is installed. The check opens a page with a collapsed block, saves the page from outside Neovim, runs `:checktime`, and fails unless the window still folds with `vim.lsp.foldexpr()` and the block is folded. It fails without this fix.

`mise run nvim:lazyvim-check` passes even with the bug on open. It runs Neovim headless, where `foldclosed()` evaluates `foldexpr` and Neovim builds the folds before the plugin closes them. Only Neovim running in a terminal showed that bug and the fix, so a change that brings the bug back will pass the check.

## Risks / Trade-offs

- [After a reread, a block the reader opened with a click in the fold column folds again, because its `collapsed:: true` is still in the file] → This is what Logseq shows. The fold keys remove the line when they open a block.
- [A page with no folds keeps its windows on the waiting list] → The list is checked only after a folding answer, and a page with no folds has no collapsed block to close.
