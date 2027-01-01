## Why

A person who pastes a copied outline into the live view's block editor gets one block with literal `- ` lines inside it ([Issue #2270](https://github.com/codekiln/logseq-gardener/issues/2270), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Logseq 0.10.15 turns pasted Markdown blocks, or paragraphs split by blank lines, into blocks below the edited one, with their nesting kept ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L118-L177)). Moving a note from another page or app into an outline is common, and fixing it by hand means splitting and indenting each block. The browser could write each block with a request of its own, but then Neovim would record one undo step for each, so the view sends the paste as one edit, as Enter does. The design's Context lists what Logseq does that this change leaves out.

## What Changes

- In the live view's block editor, pasting text that holds a Markdown outline, or paragraphs separated by blank lines, adds one block for each pasted block or paragraph, with its nesting kept, as Logseq 0.10.15 does. Other text goes in at the caret, as before.
- The browser sends the paste as one edit request with the editor's text and the pasted text, so the new blocks arrive in one `workspace/applyEdit` and one undo step in Neovim.
- After the paste, the editor opens at the end of the last pasted block, as in Logseq.
- The live view's How-To, the book's live-view lesson, the outline-editing audit page and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement for pasting blocks in the block editor.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`blocks.rs`, `http.rs`, `mod.rs`, `live.js`).
- `tests/lsp_live_view.rs`.
- Docs: the live view's How-To, the book's live-view lesson and the Logseq-Desktop-in-Neovim outline-editing page.

## Citations

- [Parity With Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
