**Decision:** The block editor asks `lsg lsp` for completion items with a new request, `POST /_lsg/live/complete`, that carries the view's token, the page version, the block's line, the editor's text and its caret. `lsg lsp` puts the editor's text in place of the block's own lines in that version's buffer text, runs the same code that answers `textDocument/completion`, and returns each item's label, detail and the editor text it replaces. The browser shows the items in a menu under the caret and writes the chosen item into the editor only. The menu answers for links, tags, property keys and property values; other completion kinds return no items until their own issues.

## Context

`textDocument/completion` in `crates/logseq-gardener-lsp/src/features/completion.rs` reads the buffer, finds the completion context at the cursor with the SDK's `completion_context_with`, ranks candidates with `completions_for`, turns each into an LSP item with a text edit, and appends first-party plugin items. The `language-server` capability settles which pages it offers: pages without a file, aliases, property pages and built-in pages.

The block editor in `live.js` is a `textarea` holding the block's own text, as `/_lsg/live/block` returns it from `blocks::own_lines`. What the person types stays in the textarea until they leave the block or press an outline key; then `/_lsg/live/edit` sends it to Neovim.

Logseq 0.10.15 starts the page search on `[[` and the tag search on `#` ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L651-L655)), and the property search on `::`. It shows matches in a menu under the caret ([`page-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L176), [`property-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L250-L268)); `Up` and `Down` move in it and `Enter` writes the choice.

## Goals / Non-Goals

**Goals:**

- The browser offers the same items in the same order as Neovim at the same place, so a person learns one set of names.
- The menu works on text the person has typed but not yet sent to Neovim.

**Non-Goals:**

- `/` commands, `<` block commands and `((` block references. Their items move the caret or edit other blocks; the issues that follow reuse this menu and this request.
- Writing the chosen item to the buffer at once. It reaches the buffer when the person leaves the block, as any typing does.

## Decisions

### One completion function for Neovim and the browser

`completion.rs` gains `items_at(server, uri, text, offset)`, which holds the body of the current handler after the buffer is read: context, candidates, items and plugin items. `textDocument/completion` calls it with the buffer's text; the live view calls it with the edited text. Alternative considered: a second, smaller function for the browser. Rejected: two copies drift, and the issue asks for the same items in the same order.

### The edited text stands in for the block

`lsg lsp` writes the editor's text as the block's lines, with the block's indent and bullet as `blocks::write_block` writes them, in place of the block's own lines in the text of the version the browser names. The caret maps to the same place in the written lines. Each item's range maps back from the written lines to the editor's text: a column on a written line, less the line's indent and bullet, is the column in the editor's line. The browser counts the caret and ranges in UTF-16 code units, as a `textarea` does, and `lsg lsp` converts them.

Running on the whole page keeps the context right where it depends on lines above the block, such as a property value on a continuation line of the block's properties.

### Only link, tag and property contexts answer

The request returns no items for other completion kinds, so a `/` or `((` typed in the browser opens no menu that would write half of what Neovim writes. An item that carries a command or extra edits never reaches the browser, since only block references and `/` commands carry them.

### The menu asks after each change it may answer

After each `input` event, the browser asks when the text before the caret on its line holds `[[`, `#` or `::`, and drops an answer that arrives after a newer request. No items closes the menu. While the menu is open, the editor's keydown handler gives `Up`, `Down`, `Enter` and `Escape` to the menu before any other binding, so the block-moving keys of [Issue #2238](https://github.com/codekiln/logseq-gardener/issues/2238) give way to it whichever change merges second. A `mousedown` on an item keeps the focus in the editor, so a click picks the item without the blur that sends the block.

### Logseq parity rule

The candidates are the language server's, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) follow the completion requirements of the `language-server` capability. The requirement points to them instead of restating them.

## Risks / Trade-offs

- [A version from another editor arrives while the menu is open, so the request names an old version and gets `stale`.] → The menu closes; the next keystroke after the redraw asks again, as the editor names the version it opened at.
- [First-party plugin items read the indexed document, not the edited text.] → The page maturity plugin checks only that the cursor is on a page property line; the browser rarely edits the first block's properties, and Neovim behaves the same on an unsaved buffer.

## Migration Plan

No migration.
