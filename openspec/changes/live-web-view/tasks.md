## 1. Share the preview's setup

- [x] 1.1 Move the options `lsg preview` prepares with, its layout cache folder and its content types into the SDK's `site` module, and make `lsg preview` use them; its tests still pass
- [x] 1.2 Add `SiteOptions::source_anchors`, which writes `source-block-N` for every block of a page's own outline in `get` and `render_text`; test that it is off by default and that publishing's bytes do not change

## 2. The view in `lsg lsp`

- [x] 2.1 Add the `live` feature module: the site thread that prepares the garden, answers routes, renders buffer text, coalesces snapshots and prepares again after a quiet period
- [x] 2.2 Read `<main>` into a tree of blocks, compare it with the last render and build a replace or splice of the deepest changed block, or the whole `<main>`; unit-test a changed nested block, an added block, a removed block, a changed title and unbalanced markup
- [x] 2.3 Write `data-lsg-line` on each block from its `source-block-N` anchor and the rendered text; unit-test the lines of the spec's example
- [x] 2.4 Add the HTTP thread: pages with the live script and token, assets, the event stream, the block text, the edit endpoint, the `Host` and token checks
- [x] 2.5 Add `lsg.liveView` to `commands.rs` and the server's command list; start the view on the first call and answer with the page's address
- [x] 2.6 Send buffer snapshots from `did_open` and `did_change` to the running view, and file changes from the watcher and `didChangeWatchedFiles`
- [x] 2.7 Handle edits in the main loop: the version check, the block's own lines, `send_edits`, pending edits settled by the next change, `applied: false` and the 2-second deadline in `select!`
- [x] 2.8 Integration test over a real `lsg lsp` session: start the view, fetch the page, change the buffer and read the update from the event stream, send an edit and see the `workspace/applyEdit` request, answer with a change and see `landed`; a stale edit and a request without the token

## 3. The browser script

- [x] 3.1 Write `live.js`: open the event stream for the page's route, apply a splice or a whole `<main>`, keep the scroll position, run the page initializers on replaced elements, show and clear the notice
- [x] 3.2 Add click-to-edit: the textarea with the block's own text, Enter, Shift+Enter, Escape, and the result shown beside the block

## 4. Neovim

- [x] 4.1 Add `lua/lsg/live.lua`, the `:Lsg live` subcommand and `keys.live = "<localleader>V"` with its which-key name; test the command with a stub client and with no client
- [x] 4.2 Try it with `mise run nvim:try --garden <logseq-encode-garden>`: type in a journal and the largest page, edit a block from the browser, type a link to a new page and save; record the timings on the findings page

## 5. Docs

- [x] 5.1 Add a How To for the live view, with the `lsg.liveView` command for other editors
- [x] 5.2 Update the Logseq Desktop in Neovim audit and the Neovim cheat sheet with `<localleader>V` and `:Lsg live`
- [x] 5.3 Update `lsg/Live-Web-View-Prototype` with what the view measured, and add today's journal entry
