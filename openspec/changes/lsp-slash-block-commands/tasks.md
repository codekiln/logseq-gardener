## 1. Server

- [x] 1.1 Plan the heading, marker and priority edits for a typed `/` command in `index/slash_commands.rs`, sharing the marker and priority edits of `index/task_markers.rs` and `index/priorities.rs`, with tests
- [x] 1.2 Accept digits after the first letter in the `/` context, and pass the buffer's text to `completions_in`, with tests in `index/completion.rs`
- [x] 1.3 Answer a block edit as `additionalTextEdits`, with an end-to-end test in `tests/lsp_completion.rs`

## 2. Docs and checks

- [x] 2.1 Mention the new commands in `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text
- [x] 2.2 Check `/todo`, `/a` and `/h2` in headless Neovim with codekiln's configuration, and measure the request on the encode garden
