## Why

In Logseq 0.10.15 a person renames a page by clicking its title and typing a new name ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L242-L311)). The live view can't rename a page, so a person who is reading a page in the browser has to go back to Neovim and use `<leader>cr` ([Issue #2522 · Rename a page by editing its title in the live view, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2522)). `lsg lsp` already plans the rename, with Logseq's merge, namespace and refusal rules, for `textDocument/rename`, so the view needs only a way to start it.

## What Changes

- A click on the page's title in the live view opens an input with the title. Enter or leaving the input asks Logseq's question in the browser, and Yes renames the page. Escape puts the old name back.
- `lsg lsp` answers whether a new name renames the page, merges it into another page, changes nothing or is refused, so the browser asks the right question.
- On Yes, `lsg lsp` plans the rename `textDocument/rename` plans and sends it to the Neovim that holds the page as one `workspace/applyEdit`. The file rename and the link edits land in Neovim as they do after `<leader>cr`.
- The browser then goes to the renamed page, or to the page it merged into.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: rename a page by editing its title.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: a new `rename.rs`, a route in `http.rs`, the waiting renames in `mod.rs`, and the title editor in `live.js` and `live.css`.
- `crates/logseq-gardener-lsp/src/features/live/page_menu.rs`: the page state says whether the page is a journal, whose title Logseq doesn't let a person edit.
- Tests: `tests/lsp_live_view.rs` and a new `.mise/tasks/live/rename-browser-test.py`.
- Docs: the rename row on the Links and Pages audit page, the How To for the live view, and a journal entry.
