## 1. Zoom

- [x] 1.1 Add `lua/lsg/zoom.lua`, which zooms a window into the block under the cursor and out to its parent or the whole page with its own `foldexpr` and `foldtext`
- [x] 1.2 Make `lua/lsg/fold.lua` skip blocks outside a zoom and close the outside folds again after a fold key
- [x] 1.3 Make `lua/lsg/display.lua` keep a zoomed window's fold options when it sets them again
- [x] 1.4 Add `:Lsg zoom [in|out]` and the default keys `\z` and `\Z`

## 2. Check it

- [x] 2.1 Add `tests/nvim/zoom.lua` to `mise run lsp:nvim-check`, and check that it fails when the fold keys write `collapsed::` outside the zoom
- [x] 2.2 Add `zoom` to the subcommands `tests/nvim/defaults.lua` expects
- [x] 2.3 Zoom into a block on a journal page of a copy of a garden codekiln keeps

## 3. Document it

- [x] 3.1 Mark zoom Works on `lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing`, and update the block-reference gap on `lsg/Ref/Logseq-Desktop-in-Neovim/Block-References-and-Embeds`
- [x] 3.2 List `\z` and `\Z` on `lsg/Ref/Neovim-Cheat-Sheet`
- [x] 3.3 Add a zoom step to book lesson 04, list `\z`, `\Z` and `:Lsg zoom` on its Covers: line, and press the keys in `mise run nvim:first-session`
