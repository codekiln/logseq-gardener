## Why

In Logseq Desktop 0.10.15, `mod+d mod+a` opens the current page's file in the app the system uses for it, `mod+d mod+i` shows the file in its folder, and a command copies the file's path ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L496-L506), [`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L862-L883)). In LazyVim with `lsg`, a person types `:!open %` and has no way to copy the path, so the Keyboard Shortcuts audit marks the row Partly ([Issue #1734](https://github.com/codekiln/logseq-gardener/issues/1734)).

## What Changes

- Add `:Lsg open`, on `\o`, which opens the page's file in the app the system uses for it.
- Add `:Lsg open folder`, on `\O`, which shows the file in its folder in the system's file manager.
- Add `:Lsg path`, on `\yf`, which copies the file's full path, beside `\yp` that copies the page's name.
- In the Journals view, each acts on the journal under the cursor, or on a linked reference the page that holds it.
- Update the Keyboard Shortcuts audit row, the cheat sheet and `:help lsg`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds requirements for opening the page's file in its app or folder and copying its path.

## Impact

- `lua/lsg/files.lua` (new), `lua/lsg/keys.lua`, `lua/lsg/init.lua`, `lua/lsg/commands.lua`, `lua/lsg/journals.lua`.
- `doc/lsg.txt`, the Keyboard Shortcuts audit page, the Neovim cheat sheet.
- No server change: the plugin reads the buffer's file name.
