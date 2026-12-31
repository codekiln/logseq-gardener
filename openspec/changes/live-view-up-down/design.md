**Decision:** The browser handles `Up` and `Down` alone, with no change to `lsg lsp`. On the block's first visual row, `Up` sends the editor's text as leaving the block does today and opens the editor of the previous block of the page's own outline that a fold doesn't hide; `Down` on the last visual row does the same with the next block. The new editor puts the caret on the last line of the block above, or the first line of the block below, at the column the caret had in its own line, as Logseq 0.10.15 does.

## Context

The block editor in `live.js` opens on a click, sends its text on Escape or blur, and turns Enter, Tab, Backspace, Delete and the move keys into actions on `/_lsg/live/edit`. An outline action names the next block's line in its answer, and the browser reopens the editor there once the page version that holds the edit is drawn. A plain text edit returns no line, so nothing reopens.

Logseq 0.10.15 binds `Up` and `Down` (and `Ctrl+P`, `Ctrl+N`) to `shortcut-up-down` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L273-L277)). `keydown-up-down-handler` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2585-L2605)) collapses a selection to its start (`Up`) or end (`Down`). Otherwise, on the first visual row for `Up` or the last for `Down`, `move-cross-boundary-up-down` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2558-L2583)) saves the block when its text changed and opens the previous or next block that is not inside a collapsed block. It passes `[direction column]`, where the column is the caret's distance from the last newline before it (`get-first-or-last-line-pos` in `util.cljc`), and `text-range-by-lst-fst-line` in [`property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor/property.cljs#L26-L35) puts the caret at that column of the target's last line (`Up`) or first line (`Down`), or at the line's end when the line is shorter. With no block there, the caret goes to the start or the end of the text. Logseq decides the row by measuring a copy of the text (`textarea-cursor-first-row?` in `cursor.cljs`), so a long line that wraps counts as several rows.

## Goals / Non-Goals

**Goals:**

- A person writes down a page in the browser from block to block with the arrow keys, and each block's text reaches the Neovim buffer before the next editor opens.
- The caret lands where Logseq puts it.

**Non-Goals:**

- `Ctrl+P` and `Ctrl+N`. Browsers keep `Ctrl+N` for a new window, and `Ctrl+P` prints outside macOS, so a page can't rely on them; macOS already moves the caret a line with them inside the textarea.
- Selecting blocks with `Shift+Up` and `Shift+Down`, which Logseq starts from the editor's edge. The live view selects no blocks yet.

## Decisions

### Only the browser changes

Moving to another block is leaving one block and clicking the next, which the editor already does: send the text as blur does, then open the next editor once the page holds the edit. A server action was considered and rejected: the server has nothing to compute, since the browser knows which blocks are shown and which folds are closed, and Neovim's buffer has no notion of the browser's folds.

### The next block is the nearest shown block of the page's own outline

The browser lists the outline's items that carry `data-lsg-line`, in document order, keeps those the browser draws (an item inside a closed fold or a zoom has no layout box), and takes the one before or after the edited block. Blocks of an embed carry no line and are skipped, as the issue asks. Logseq's `get-blocks-noncollapse` also skips blocks inside collapsed blocks; it includes embedded blocks, which the live view can't edit.

### Rows are visual, measured on a copy of the text

The browser decides the first and last row as Logseq does, by drawing a hidden copy of the textarea's text with the same font, width and wrapping, and comparing the caret's top with the top of the text's start or end. A rule on logical lines alone was considered and rejected: on a long line that wraps, `Up` from the second row would leave the block instead of moving the caret up a row.

### The next editor finds its block by position

A text edit can replace the edited block's element, and the block below may be its own first child, so the browser keeps the target's position among its parents' children, as `edit` already does, and opens the editor on the block at that position once the page version that holds the edit is drawn. An edit that doesn't land shows its result beside the block, as today, and no editor opens.

### Logseq parity rule

The keys move between blocks of one page and decide no page `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The hidden copy measures differently from the textarea, such as with a font that hasn't loaded.] → The copy takes its styles from the textarea when the key is pressed; at worst a key moves the caret one row instead of leaving, and the next press leaves.
- [Keys pressed while the text is on its way to Neovim go nowhere.] → The same limit as Tab and Enter, recorded in [Issue #2167](https://github.com/codekiln/logseq-gardener/issues/2167)'s design.

## Migration Plan

No migration.
