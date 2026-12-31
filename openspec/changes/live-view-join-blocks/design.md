**Decision:** In the live view's block editor, Backspace at the start of a block and Delete at the end of one join two blocks, following Logseq 0.10.15's rules for which blocks join, where the children go and which `id::` stays. `lsg lsp` computes each join as one `workspace/applyEdit` beside the Enter, Tab and Shift+Tab edits, and answers with the line of the joined block and the place of the join, so the browser opens the editor there.

## Context

[Issue #2167](https://github.com/codekiln/logseq-gardener/issues/2167) ([`archive/2026-12-31-live-view-outline-keys/design.md`](../archive/2026-12-31-live-view-outline-keys/design.md)) gave the block editor Enter, Tab and Shift+Tab. The browser posts `/_lsg/live/edit` with an `action`, `lsg lsp` computes the new page text in `blocks::plan`, sends the lines that differ as one `TextEdit`, and answers `landed` with the line of the block the editor opens on next once Neovim's change holds them.

Logseq 0.10.15's editor, in [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs) (read at the `0.10.15` tag):

- Backspace with the cursor at 0 and no selection calls `delete-block!` without the children ([`keydown-backspace-handler`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2728-L2765)). On the page's first top-level block it does so only when the text is blank.
- [`delete-block!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L825-L869) does nothing when the page has one block, or when the block has children and the block to its left, its previous sibling or else its parent, has children too. Otherwise it removes the block and saves the previous visible block, the one `get-prev-block-non-collapsed-non-embed` finds in the page, with the removed block's text appended ([`move-to-prev-block`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L790-L817)). The appended text loses its properties (`property/remove-properties`), and the upper block's built-in properties, such as `id::` and `collapsed::`, are set aside before the join. The editor opens on that block with the cursor at the end of its old text.
- When the removed block is referenced (`:block/_refs`), the joined block takes the removed block's UUID and its properties (`:block.temp/additional-properties`), so references to the removed block find the joined one.
- The removed block's children go to the block to its left ([`-del`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L197-L230) in `outliner/core.cljs`), which `delete-block!` has just checked has no children.
- Delete with the cursor at the end and no selection calls [`delete-concat`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2659-L2702): the next block is the first child when the block is expanded and has children, and the right sibling otherwise. It does nothing when there is none, when that first child has children, or when the block is collapsed and the right sibling has children. It appends the next block's whole content, properties included, unless the next block is referenced; then it appends the content without properties and takes the next block's UUID and properties, as Backspace does. The cursor stays where it was.

## Goals / Non-Goals

**Goals:**

- A person fixes a mistaken Enter in the browser with Backspace or Delete, and clears empty blocks, as in Logseq.
- A join keeps every block that remains, and every child, in its place in the outline as Logseq does.
- Every join is confirmed the way the other block edits are.

**Non-Goals:**

- Backspace and Delete with a selection, or inside the text: the text box already deletes characters.
- Logseq's other Backspace cases: a numbered list's own order, the `/` and `<` command menus, deleting a pair of brackets, and blocks in an embed or a zoomed-in block, which the live view doesn't show.
- Removing selected blocks, which Logseq does with Backspace on a block selection. The live view has no block selection.
- Logseq's logbook drawers, which `move-to-prev-block` strips. The live view shows them as text.
- Joining the first block into the page's properties. In Logseq, `key:: value` lines at the top of a page are a block of their own, and Backspace on the first bullet joins into it; the live view draws them as the page's properties, so Backspace on the first bullet keeps its text.
- `key:: value` lines inside a code fence. The join treats them as properties, as `with_collapsed` already does.

## Decisions

### Follow Logseq's join rules, including the joins it refuses

Logseq refuses to join a block with children into a block whose children would mix with them, and Delete refuses a join that would move grandchildren. The view follows the same rules, so a page edited in the browser looks as it would after the same keys in Logseq. A refused join answers `landed` with the block's own line, and the editor stays where it was, as Tab on the first block does.

Alternative considered: always allow the join and let the children follow the joined block. Rejected: the result would differ from Logseq's, and the issue asks to follow Logseq.

### Treat a block that writes `id::` as referenced

Logseq decides which block's identity survives from the database: a referenced lower block gives the joined block its UUID. `lsg lsp` reads Markdown, where Logseq writes `id::` on a block when something references it, and leaves it there after the reference is gone. So `lsg` treats any `id::` as a reference: when the lower block has one, the joined block takes that `id::` and the lower block's other property lines, which replace the upper block's of the same name, and the upper block's `id::` is dropped; otherwise the upper block keeps its own. Looking up references in the index would be closer, but it could miss references from pages that aren't indexed yet.

The upper block's references break when both blocks have an `id::`. The issue accepts this: it is what Logseq does.

### Keep the properties the way each key does

Backspace drops the lower block's property lines when the lower block has no `id::`, and Delete keeps them as text, because Logseq's `move-to-prev-block` strips properties and `delete-concat` doesn't. Both keys put the joined block's property lines right after its first line, where Logseq writes them.

### Delete at the end means the end Logseq shows

The live view's editor shows a block's `id::` and `collapsed::` lines, which Logseq's editor hides. So Delete joins with the cursor at the end of the text, or at the end of the text before those lines when they end it, where Logseq's cursor would be. Backspace and Delete with Ctrl, Alt, Meta or Shift held stay the text box's own, as Logseq binds only the plain keys.

### One function for the join, beside `plan`

`blocks::join` computes both keys: it finds the upper and lower blocks, removes the lower block's own lines, and rewrites the upper block's own lines. It returns the new text, the joined block's line and the join's place in the joined block's text, or no line when Backspace removed the page's first block. It sits beside `plan` instead of inside it so that the move edits of [Issue #2190](https://github.com/codekiln/logseq-gardener/issues/2190), which change `plan` at the same time, merge without conflict.

### The server reports where the cursor goes

After Enter the browser knows where the cursor goes: the start of the new block. After a join it doesn't, because the joined block's `id::` and other hidden lines move. The answer carries `caret`, counted in UTF-16 code units, which is how JavaScript counts a string's length; Rust counts them with `encode_utf16`. The pending edit keeps `caret` until Neovim's change settles it.

### The first block closes the editor

When Backspace removes the page's first block, Logseq has no block above to move to. The answer names no line, and the browser leaves the editor closed.

### Logseq parity rule

These keys change blocks inside one page and decide no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The `id::` rule can keep the wrong identity when a block has an `id::` that nothing references.] → The upper block's references break only when both blocks have an `id::`, which Logseq's own join breaks too.
- [Backspace drops the lower block's property lines, as Logseq does, which can surprise a person who sees them in the editor.] → `u` in Neovim undoes the join as one step.
- [Another session changes `blocks.rs`, `mod.rs` and `live.js` for Issue #2190 at the same time.] → The join is a separate function and request action, and the branch is rebased on `main` before it merges.

## Migration Plan

No migration.
