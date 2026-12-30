## Why

codekiln wants a web view of the garden that stays in sync with LazyVim as they type, both ways, as part of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306). Today `\v` opens `lsg preview`, which shows the file on disk and catches up only after a save and a preparation of the whole garden, about 5 seconds on logseq-encode-garden. The prototype of [Issue #1313](https://github.com/codekiln/logseq-gardener/issues/1313) showed that the `lsg lsp` process, which already holds every unsaved buffer and can edit it, can serve a page in a few milliseconds per keystroke, and [Issue #1904](https://github.com/codekiln/logseq-gardener/issues/1904) added the renderer that draws one page from unsaved text. Everything the live view needs now exists.

## What Changes

- `lsg lsp` gains the command `lsg.liveView`: given a page's URI, it starts the live web view the first time it is asked and answers with the address of the page. The view listens on `127.0.0.1` only and lasts as long as the language server.
- The live view serves the page from the buffer's current text, rendered as `lsg preview` renders it, and sends the browser each change as Neovim sends it to `lsg lsp`. It sends only the deepest block that changed, so a keystroke on a large page sends a small update instead of the whole page.
- When a change needs the garden prepared again, such as a link to a page that does not exist yet, the view keeps the last page it drew, says why the change waits, and shows it after the page is saved.
- A person can click a block in the browser, change its text and press Enter. The view asks Neovim to change the buffer with `workspace/applyEdit`; the buffer stays unsaved, as if the person had typed the change. The browser learns whether the edit landed from Neovim's next change, not from its `applied` answer.
- The Neovim plugin gains `:Lsg live` and `<localleader>V`, beside `:Lsg preview` and `<localleader>v`, to open the live view of the current page.
- `SiteOptions` gains a switch that marks every block of a rendered page with its source anchor, which the live view uses to name blocks by line.

## Capabilities

### New Capabilities

- `live-web-view`: the web view that `lsg lsp` serves of the pages Neovim is editing: how it starts, what it draws, how changes reach the browser, edits from the browser, and the Neovim command and key that open it.

### Modified Capabilities

None. `lsg preview` and its `\v` key keep their behavior; the live view's Neovim command and key are part of the new capability.

## Impact

- `crates/logseq-gardener-lsp`: a `live` feature module with the HTTP thread, the rendering thread and the browser script; `sync.rs` sends each buffer change to the view when it runs; `commands.rs` adds `lsg.liveView`; the main loop waits on the view's channel and on edit deadlines beside the file watcher.
- `crates/logseq-gardener-sdk`: one `SiteOptions` field that `lsg publish` and `lsg preview` leave off, so their pages do not change.
- `lua/lsg`: `live.lua`, the `live` key and the `:Lsg live` subcommand.
- Docs: a How To for the live view, which also documents `lsg.liveView` for other editors, the Logseq Desktop in Neovim audit and the Neovim cheat sheet.
- [Issue #1906 · Add live page events and edits to the Plugin Host API](https://github.com/codekiln/logseq-gardener/issues/1906) builds its plan, `openspec/changes/live-plugin-host-api`, on the page versions, block lines and edit results this change serves. Site plugins do not run in the live view until then, as they do not run in `lsg preview`.
