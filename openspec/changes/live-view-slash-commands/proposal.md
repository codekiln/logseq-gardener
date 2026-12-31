## Why

In the live view's block editor, typing `/` or `<` does nothing: the menu that [Issue #2239](https://github.com/codekiln/logseq-gardener/issues/2239) added answers only links, tags and properties. A person who learned `/TODO`, `/h2`, `/Link` or `<quote` in Logseq, or in Neovim's `/` menu, has to type the result by hand in the browser. This is [Issue #2240](https://github.com/codekiln/logseq-gardener/issues/2240), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- Typing `/` in the block editor, or `<` at the start of a line, opens the same menu with Logseq's commands in Logseq's order, the same commands Neovim's completion offers.
- A command that changes only the block, such as `/TODO`, `/h2`, `/Tomorrow`, `/Link` or `<quote`, writes into the editor what Neovim writes, with the caret where Logseq puts it. `Tab` moves to the next stop of a command that has one, such as the label of `/Link`.
- A command that changes other blocks, such as a template or `/Number children`, goes to the buffer as one edit when the person picks it, as the outline keys do, and the editor opens again where the caret lands.
- The How To for the live view, the audit row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: the completion requirement stops excluding `/` and `<` commands, and a new requirement runs them from the block editor.

## Impact

- `crates/logseq-gardener-lsp/src/features/completion.rs`: the ranked candidates are reachable on their own, so the live view reads each command's cursor stops and block edits.
- `crates/logseq-gardener-lsp/src/features/live/` (`complete.rs`, `http.rs`, `mod.rs`, `live.js`).
- `tests/lsp_live_view.rs`.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser`, the book's live view lesson and the Logseq-Desktop-in-Neovim audit.
