**Decision:** The browser binds `Mod+Up`, `Mod+Down` and `t o` and chooses the blocks to fold as Logseq 0.10.15 chooses them. It sends all the folds of one key press in one request: the fold request gets a `lines` field for the other blocks, and `lsg lsp` writes every block's `collapsed::` in one `workspace/applyEdit`. In the block editor, the key goes on the edit request as a `collapse` or `expand` action, so the typed text and the fold land as one edit, and the editor opens again on the block.

## Context

A click on a block's arrow posts the block's line, the page version and the new fold to `/_lsg/live/fold` ([Issue #2187](https://github.com/codekiln/logseq-gardener/issues/2187)). `lsg lsp` gives the block the text `blocks::with_collapsed` writes and sends it through `send_edit`, the path every browser edit takes. The selection from [Issue #2272](https://github.com/codekiln/logseq-gardener/issues/2272) lives in `live.js`, and the page's redraw keeps it on the same blocks. The block editor sends its text with an action on `/_lsg/live/edit` and opens again on the line the answer names.

Logseq 0.10.15 binds `mod+up` to `:editor/collapse-block-children`, which runs `collapse!`, and `mod+down` to `:editor/expand-block-children`, which runs `expand!` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L310-L314)). Both work while editing and while not. `t o` is `:editor/toggle-open-blocks`, which runs `toggle-open!` and works only outside the editor ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L533-L534)). In [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3510-L3673):

- `collapse!` closes the edited block, or each selected block, when it has children. With neither, it closes every shown block with children at the deepest level that has one.
- `expand!` opens the edited block, or each selected block. It opens only that block: its children keep their folds. With neither, it opens every closed block at the shallowest level that has one.
- `toggle-open!` opens every closed block of the page when any block is closed, and otherwise closes every block that has children.
- `set-blocks-collapsed!` saves the edited block first, and writes the folds of one call in one outliner transaction, so one undo step.

## Goals / Non-Goals

**Goals:**

- A person folds and unfolds blocks in the live view with Logseq's keys, and Neovim's buffer gets the same `collapsed::` lines a click on the arrows writes.
- One key press is one undo step in Neovim.

**Non-Goals:**

- `Mod+;`, Logseq's `toggle-collapse!`. The issue names three keys; `Mod+;` can follow in its own issue.
- The folds of a page no Neovim has open. Like the other keys, these keys need the buffer; the arrow still folds such a page in the browser.
- `t o` on the published site. The site's `t` keys come from `shell.js`, and a fold there has nowhere to be written.

## Decisions

### Follow Logseq's code where the issue's summary differs

The issue says `Mod+Down` opens "every block under" the edited block, and that `t o` closes "every top-level block". Logseq's `expand!` opens only the edited or selected block, and `toggle-open!` closes every block with children, at every level. The view follows the code, as [Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md) asks.

### Each press with nothing selected closes one more level

With nothing edited or selected, Logseq's `collapse!` picks the deepest level of shown blocks that have children, including blocks already closed, and closes them. When the deepest shown blocks with children are already closed, the press changes nothing, and Logseq stops there. The view picks the deepest level of shown blocks that have children and are open, so each press closes one more level until only the top level is closed. This differs from Logseq only where Logseq's press does nothing.

### One request per key press

The fold request takes an optional `lines` list beside `line`. `lsg lsp` applies `with_collapsed` to each block, from the last block up, so the earlier lines stay put while the later blocks change, and sends the result as one edit. Sending one fold request per block was considered and rejected: `t o` on a long page would make one undo step and one redraw per block, and each request would have to wait for the previous redraw, because each added `collapsed::` line moves the blocks below it.

### The edited block's fold goes with its text

In the block editor, the key sends the editor's text with the action `collapse` or `expand`. `lsg lsp` puts the text in the block as a text edit does and then sets the fold, in one edit, and the editor opens again on the block at the same caret. Logseq also saves the block before it folds it. A fold request after a text edit was considered and rejected, because it makes two undo steps. The browser sends nothing when the key would change nothing: `Mod+Up` on a block with no children or with `collapsed:: true` already, and `Mod+Down` on a block without it. A person who deletes the `collapsed::` line in the editor and presses `Mod+Down` sends nothing until they leave the block, which then saves the text without the line; Logseq saves at once. The editor's text holds the block's `collapsed::` line, so the browser reads the fold from the text, not from the drawing, which the view may have opened around Neovim's cursor.

### The keys read the folds the file holds

The view opens the closed blocks around Neovim's cursor without writing to the file. The browser marks each block it opens that way, and the keys count it as closed, as the file has it. Without the mark, `Mod+Up` would pick such a block again at each press, since the file already closes it and no redraw follows, and `t o` would close every block where Logseq opens that one.

### Only blocks with children fold

Logseq's `collapsable?` also counts a block that holds a query, and a block with a title when `:outliner/block-title-collapse-enabled?` is set. The live view draws no arrow on such a block and folds no query result, so its keys fold only blocks with children, as its arrows do.

### `t o` is a key sequence

`t` then `o` within a second, outside any text field and with no modifier, as `shell.js` reads its `t` keys. `shell.js` has no `t o`, so the two scripts don't compete for it. A key that `shell.js` takes, such as the second `t` of `t t`, ends the sequence.

### Logseq parity rule

The keys change block properties on a page the view already shows and decide no page `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The browser reads the folds from its drawing and its marks, not from the buffer.] → A fold Neovim changed since the last redraw is read after that redraw, as for every other key. Reading the buffer for each press would need a new request and was left out.
- [Keys pressed while an edit is on its way wait for it.] → The folds queue behind the pending edit, as the selection's keys do.

## Migration Plan

No migration. The fold request without `lines` works as before.
