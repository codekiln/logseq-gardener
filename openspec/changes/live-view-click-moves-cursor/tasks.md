## 1. Server

- [x] 1.1 Let `commands::show_document` take a selection, and keep its callers' behavior
- [x] 1.2 Read an optional `line` and `version` in the visit body, and pass them to the main loop with the page
- [x] 1.3 In `visit`, check the version against the page's latest, find the column after the block's marker in the text that version was drawn from, and send the selection
- [x] 1.4 Tests in `tests/lsp_live_view.rs` for each server scenario of the requirement

## 2. Browser

- [x] 2.1 In `live.js`, post a visit with the route, line and version on a click on a block's text, note the block as the one last scrolled to, and mark Neovim's cursor again when the editor closes
- [x] 2.2 Tests in `tests/live-view.test.cjs` for the posted visit and for Neovim's answer that doesn't scroll

## 3. Neovim

- [x] 3.1 Extend `tests/nvim/live_follow.lua`: a visit with a line moves the cursor to the block's text, `<C-o>` returns, and the plugin sends `lsg.liveCursor` with that line once
- [x] 3.2 Try it with `mise run nvim:try` on a copy of logseq-encode-garden: click blocks in the browser, check Neovim's cursor moves, the browser doesn't jump, and `<leader>uV` off keeps Neovim still

## 4. Docs

- [x] 4.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the live view's row in the Logseq Desktop in Neovim audit
- [x] 4.2 Write the journal entry file and the pull request's Changelog bullet
