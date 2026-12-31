## Why

codekiln wants LazyVim and the rendered view "side by side with them live sync'd" ([Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Today the live view stays on the page `\V` opened: after `gd` to another page, the browser still shows the old one until the person presses `\V` again, so side by side breaks on the first link followed. Logseq's own main view always shows the page being edited, so following the page is the closest match to Logseq. Neovim has to tell the view which page it shows, because the language server hears which files are open, not which one is on screen. Some people keep the browser on one page while they write elsewhere, so following needs a switch. The design's Context weighs the options for who the browser follows when several Neovims share one server.

## What Changes

- The live view follows the page of the buffer you switch to in Neovim, by `gd`, a picker or any other buffer switch, without `\V`.
- Only a garden page that `lsg lsp` is attached to moves the browser; a terminal, the file explorer or a file outside the garden leaves it where it is.
- When several Neovims share one `lsg lsp`, the browser follows the one that last pressed `\V`.
- New `lsg lsp` command `lsg.liveFollow`, which the Neovim plugin sends when you enter a buffer.
- New `setup()` option `live_follow` (on by default), with a `Snacks.toggle` `lsg_live_follow` on `<leader>uV`.
- The How To and the audit row say the browser follows Neovim.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: adds a requirement that the browser follows the page Neovim switches to, and a switch to turn that off.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`mod.rs`, `site.rs`, `live.js`) and the command list in `features/commands.rs`.
- `lua/lsg/live.lua`, `lua/lsg/init.lua`, `lua/lsg/toggle.lua`.
- `tests/lsp_live_view.rs` and the Neovim plugin's tests.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser`, the Logseq-Desktop-in-Neovim audit, the keymap pages.
