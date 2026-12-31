**Decision:** In the live view's block editor, Enter splits the block, Tab and Shift+Tab move it, and Escape or a click elsewhere sends its text, all as Logseq 0.10.15 does. `lsg lsp` computes each of these as one `workspace/applyEdit`, following the Neovim keys in `lua/lsg/outline.lua`, and confirms it from Neovim's next change as text edits are confirmed today.

## Context

The live view ([`openspec/changes/archive/2026-12-30-live-web-view/design.md`](../archive/2026-12-30-live-web-view/design.md)) opens a text box on a block when the person clicks it. The browser posts the new text to `/_lsg/live/edit` with the block's line and the page version it drew; `lsg lsp` sends Neovim a `workspace/applyEdit` that replaces the block's own lines, and reports `landed` only when Neovim's next change to the buffer holds the text. Plugins send the same request through the plugin host's `edit`.

Logseq 0.10.15's editor, in [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L536-L568):

- Enter splits the block at the cursor. The text before the cursor stays; the text after it, with leading whitespace trimmed, becomes a new block, and the editor opens on the new block at its start ([`insert-new-block-aux!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L487-L511)).
- The new block is the first child when the block has children and is expanded, and the next sibling otherwise ([`outliner-insert-block!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L429-L454)).
- When the text before the cursor is blank and the text after it is not, an empty block goes in above, and the editor opens on the empty block ([`insert-new-block-before-block-aux!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L464-L485)). The block keeps its properties, such as `id::`.
- Logseq's editor doesn't show a block's `id::` and `collapsed::`, so Enter never moves them to the new block. The live view's editor shows every line, so the server keeps those two properties on the block when it splits it.
- Inside a code fence, Enter adds a line ([`keydown-new-block`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2449-L2514)).
- Tab and Shift+Tab run `indent-outdent-blocks`, which Neovim's Tab and Shift+Tab already copy in `lua/lsg/outline.lua` ([Issue #1295](https://github.com/codekiln/logseq-gardener/issues/1295)): indent under the block above at the same level, expanding it; outdent in place, or after the parent's children with `:editor/logical-outdenting? true`.
- Leaving a block, by Escape or a click elsewhere, saves its text.

No server command indents a block: the Neovim keys do it in Lua. The browser can't run that Lua, so the browser's edit has to be computed in `lsg lsp`.

## Goals / Non-Goals

**Goals:**

- A person writes an outline in the browser: Enter for the next block, Tab and Shift+Tab to place it, with each step in the buffer as Neovim would have typed it.
- The edit Tab makes in the browser is the edit Tab makes in Neovim, for the same text.
- Every structure edit is confirmed the way text edits are, so the browser never reports a change Neovim dropped.

**Non-Goals:**

- Deleting blocks, Backspace at the start of a block to join it with the one above, and moving blocks with Alt+Up and Alt+Down. They can follow in another issue, on the same request.
- Enter on an empty last child outdenting it, and Enter in a list item or a property drawer, which Logseq handles specially.
- Typing ahead while a structure edit is on its way to Neovim. Keys pressed in that moment go nowhere.
- Moving the Neovim keys into `lsg lsp`. The issue asks for one command shared by both where one exists; none does, and moving the Lua is its own change.

## Decisions

### Escape and leaving the block send the text

Logseq saves a block when the person leaves it, and once Enter makes a block, Enter can no longer be the only way to send. Escape and a click elsewhere now send the text, and the editor sends nothing when the text did not change. The old Escape threw the text away; a person who wants that back presses `u` in Neovim, which undoes the edit as one step.

Alternative considered: keep Escape as cancel and send only on a click elsewhere. Rejected: Escape is the key a Logseq user presses to leave a block, and losing their text on it would surprise them.

### One edit request with an `action`

`/_lsg/live/edit` takes an optional `action`: `text` (the default, today's edit), `split`, `indent` or `outdent`. Every action carries the editor's current text as `content`, so typing and then pressing Tab is one edit and one undo step in Neovim. `split` carries `rest`, the text after the cursor, and `content` is the text before it. The browser cuts the text, so the server never converts a cursor offset between JavaScript's and Rust's string lengths.

The server turns the action into one `TextEdit` over the lines it changes and remembers the lines it expects to find there. The answer names `line`, the block the editor opens on next: the new block after a split, the moved block after Tab. A plugin's `edit` keeps sending no `action`, so it keeps working unchanged; [Issue #2168](https://github.com/codekiln/logseq-gardener/issues/2168) can give plugins the new actions.

### `lsg lsp` computes the outline edits, as `outline.lua` does

`blocks.rs` gains the outline of a page (each block's first line and indent, skipping code fences) and the split, indent and outdent edits, following the rules of `indent_outdent_block` in `lua/lsg/outline.lua`: the same sibling and parent rules, the same removal of a sibling's `collapsed:: true` on indent, and the same direct or logical outdent. Each level is a tab, as Logseq writes and as the Neovim keys write, since the plugin turns off `expandtab` in a Logseq buffer.

A server command would be the place for both keys, per the row "an action that writes to the file" in [`.claude/rules/logseq-to-lazyvim.md`](../../../.claude/rules/logseq-to-lazyvim.md). Moving the Neovim keys onto it is a separate change with its own risk to keys people use; this change keeps the Rust next to the edit it serves, written so a later `lsg.indentBlocks` command can call it.

### An edit is confirmed by the lines it wrote

Today an edit lands when the block at its line holds the sent text. A split or a move changes several blocks, so the pending edit now keeps the text it wrote and the line it starts on, followed through Neovim's changes, and lands when the buffer holds that text there. For a text edit this checks the same lines as before. An edit that would change nothing, such as Tab on the first block, answers `landed` at once without asking Neovim, because no change would ever arrive to confirm it.

### The browser opens the next editor after the redraw

The answer to a structure edit names the page version that holds it. The browser waits until it has drawn that version, then opens the editor on the block at the named line: at the start for a new block, at the old cursor for a moved one. Opening another block while an edit is still on its way waits for that edit first, so the second editor names the newer page version and its own edit isn't refused as stale.

### Logseq parity rule

These keys change blocks inside one page and decide no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply; a page reference typed into a new block makes a page as any typed reference does, through the live view's `PrepareAgain` notice.

## Risks / Trade-offs

- [Each Enter waits for Neovim to apply the edit and the view to redraw before the next editor opens, so fast typing after Enter can lose the first keys.] → In a local view the round trip is short. The How To says to wait for the new block; typing ahead is a non-goal for now.
- [A page indented with spaces gets a tab for the level Tab adds, as it does from the Neovim key.] → Logseq writes tabs, so its pages use them already.
- [Escape now keeps text a person meant to throw away.] → `u` in Neovim undoes it as one step; the How To says so.

## Migration Plan

No migration. A person who used Escape to cancel now presses `u` in Neovim after it.
