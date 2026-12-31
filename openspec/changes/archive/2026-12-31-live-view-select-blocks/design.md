## Context

The live view's block editor sends each change as one edit request to `lsg lsp`, which turns it into one `workspace/applyEdit` to the Neovim that made the shown page version. The plugin host already removes a block with its children through that request (`action: "remove"`), and the server confirms an edit that only removes lines by the line that follows them. Nothing in the browser can select a block today: Escape sends the text and closes the editor.

Logseq 0.10.15 keeps the selection in the app's state, as a list of block elements and a direction:

- `escape-editing` selects the block being edited ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3742-L3750)).
- `shortcut-select-up-down` selects the edited block when the caret is on the text's first row for Shift+Up or its last row for Shift+Down, and otherwise extends the text selection ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3266-L3284)).
- `select-block-up-down` adds the next shown block in the key's direction, skipping the children of a collapsed block, and drops the last block it added when the key goes the other way ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1249-L1285)).
- `highlight-selection-area!` selects every block between the selection's start and a Shift+clicked block ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1234-L1247)).
- Enter runs `open-selected-block!` on the last selected block, with the caret at the end ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L292-L293), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3286-L3305)).
- Backspace and Delete run `delete-selection`, which removes the top-level selected blocks with their children in one outliner transaction and then edits the shown block before them, at its end ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L307-L308), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1079-L1099), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L871-L886)).

## Goals / Non-Goals

**Goals:**

- The keys and the Shift+click above work in the live view as they do in Logseq, and the selected blocks look selected.
- Deleting the selection is one `workspace/applyEdit`, so `u` in Neovim or `Mod+Z` in the browser brings every block back at once.
- The selection keeps its blocks when a change from Neovim redraws the page.

**Non-Goals:**

- Indenting, moving, copying and cutting the selection, which [Issue #2273](https://github.com/codekiln/logseq-gardener/issues/2273) adds.
- Up and Down moving a one-block selection, Alt+Up and Alt+Down, `Mod+A` to select the parent, `Mod+Shift+A` to select all, and selecting by dragging. Each is its own Logseq feature; the audit lists them.
- Showing the browser's selection in Neovim, or a Neovim visual selection in the browser.

## Decisions

### Keep the selection in the browser

The selection is a list of the outline's block elements and the direction it last grew, held by `live.js`. The server holds no selection: a selection changes no text, and only the browser draws it. Logseq keeps it in the app's state for the same reason.

### Follow the blocks through a redraw by the pairs the patch returns

A change from Neovim redraws only the blocks it touched. The patch already returns each replaced element paired with its new one, which the plugin host uses to report changes. The selection swaps each replaced element for its new one and drops a removed one. When the whole page is redrawn, there are no pairs, and the selection finds each block again by its path of child positions, as the block editor finds its block after an edit. A block the change didn't touch keeps its element, so it stays selected. When a replaced block has a different number of blocks inside it after the change, only the replaced block itself stays selected, since the blocks inside it no longer pair up.

Alternative: remember each block's line. A line added above the selection in Neovim would move every selected line, and the selection would slide onto other blocks.

### Select after the editor's text lands

Escape, and Shift+Up or Shift+Down at the edge of the text, send the text as Escape does today, wait for the edit to settle, and then select the block found by its path. The block keeps its path through a text edit, so the selection lands on the redrawn block. When the edit doesn't land, the block is still selected and the result shows beside it, as Logseq selects the block whatever the save does.

### Shift+Up and Shift+Down use the rows the editor draws

Logseq checks whether the caret is on the textarea's first or last drawn row, so a wrapped line counts as several rows. The live view uses the same measure that Up and Down use to leave the block ([Issue #2238](https://github.com/codekiln/logseq-gardener/issues/2238)): a hidden copy of the text with the textarea's font and width. The last row is the last one Logseq shows, before the `id::` and `collapsed::` lines its editor hides.

### One request removes every selected block

The `remove` action of `/_lsg/live/edit` takes an optional `lines` list. The server removes the block on `line` and each block on `lines`, with their children, from the text of the named version, and sends the result as one `workspace/applyEdit`. A line that starts no block makes the edit `stale`, as one does for the plugin host. The browser names every selected block; a selected child of a selected block is removed with its parent, as Logseq removes only the top-level selected blocks.

Alternative: one request per block. Each would be its own undo step in Neovim, and every request after the first would name an old version and be refused as `stale`.

The plugin host's `host.remove` sends no `lines`, so it works as before.

### After deleting, edit the block before

Logseq's `delete-blocks!` opens the editor on the shown block above the first deleted one, at its end. The live view does the same once the page is drawn at the version that holds the removal. The block above keeps its line, since the removal comes after it. When the first deleted block was the page's first, nothing opens, as in Logseq.

### Logseq's class and colour

A selected block carries the class `selected`, as Logseq's selected `.ls-block` does, and uses the same `--ls-block-highlight-color` that Logseq and the live view's cursor mark use, so a garden's theme colours both.

### The keys belong to the page outside text fields

The selection's keys act only when the focus is outside every text field, as the undo keys do, so a plugin's input keeps Backspace and the arrows.

## Risks / Trade-offs

- [A person selects blocks, types in Neovim, and deletes the selection before the browser draws the change] → The request names the shown version, and the server refuses it as `stale`, which the browser reports beside the first selected block; the selection stays for another try.
- [A selected block's children are folded, so the person can't see what Delete removes] → Logseq removes them too; the deletion is one undo step, so `Mod+Z` brings them back.
- [Selection with the class `selected` clashes with a garden's custom CSS] → Logseq's own themes style `.selected` for this purpose, so a garden written for Logseq already expects it.
