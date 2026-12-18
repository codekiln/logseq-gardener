## Why

A fold changed in Neovim stays in Neovim. The plugin reads `collapsed:: true` when a page opens and closes those blocks, but `zc`, `zo` and the other fold keys write nothing back, so Logseq still shows the old folds and Neovim forgets the new ones when the page closes. codekiln wants folds hidden by default and recorded in the file, and the Obsidian half of that request already shipped in their dotfiles ([codekiln/dotfiles#578 · keep fold state in Obsidian notes](https://github.com/codekiln/dotfiles/pull/578)). [Issue #1166 · Write collapsed:: true when a fold key changes a block's fold in Neovim](https://github.com/codekiln/logseq-gardener/issues/1166) holds the Logseq half, which belongs in this plugin because it already owns the read side.

## What Changes

- With `fold` on, the plugin wraps `zc`, `zo`, `za`, `zC`, `zO`, `zA`, `zM` and `zR` in each Logseq graph buffer. Each key runs Neovim's own command with its count. Then each block with children whose own fold is visible gets `collapsed:: true` when the fold is closed, and loses it when the fold is open.
- The line goes where Logseq 0.10.15 writes it: after the block's first line and its properties, indented by the block's indentation plus two spaces. A block without children gets none.
- The edit is an ordinary buffer edit with its own undo step, and the next write saves it.
- A click in the fold column is not covered, because Neovim reports no event for a fold change.
- The Neovim guide, the cheat sheet and the docs journal say that folds now reach the file.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds a requirement that the fold keys write the fold to the page.

## Impact

- `lua/lsg/fold.lua`: a new module with the key wrappers and the reconcile step. `lua/lsg/display.lua` attaches it when `fold` is on.
- `tests/nvim/fold.lua` and `.mise/tasks/lsp/nvim-check`: a new headless check.
- `logseq-gardener-docs/`: the Neovim guide, the cheat sheet and a journal entry.
- codekiln's dotfiles pick the change up from the plugin's install spec after the next release.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md): a fold in Neovim is stored in the file the same way Logseq stores it.
- [My/Principle/Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md): another LazyVim user with a graph gets the write side from the same install spec, with no garden logic in their own config.
