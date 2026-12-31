**Decision:** In the live view's block editor, `Mod+Shift+Up` and `Mod+Shift+Down` on macOS, and `Alt+Shift+Up` and `Alt+Shift+Down` elsewhere, move the block with its children as Logseq 0.10.15's `move-blocks-up-down` does. The browser sends them as two new actions, `move-up` and `move-down`, on the edit request that Enter and Tab already use. `lsg lsp` computes the move in `blocks.rs` by the rules of `move_block` in `lua/lsg/outline.lua`, which Neovim's `Alt+k` and `Alt+j` run, and confirms it as it confirms Tab.

## Context

[Issue #2167](https://github.com/codekiln/logseq-gardener/issues/2167) gave the block editor Enter, Tab and Shift+Tab, as actions on `/_lsg/live/edit` ([`openspec/changes/archive/2026-12-31-live-view-outline-keys/design.md`](../archive/2026-12-31-live-view-outline-keys/design.md)). Each action carries the editor's text, `lsg lsp` turns it into one `workspace/applyEdit`, and the answer names the line of the block the editor reopens on once the page shows the edit. That design left moving blocks to a later issue.

Logseq 0.10.15 binds `:editor/move-block-up` and `:editor/move-block-down` to `mod+shift+up` and `mod+shift+down` on macOS and `alt+shift+up` and `alt+shift+down` elsewhere ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L285-L289)). [`move-blocks-up-down`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L760-L799) moves the block with its children past its sibling. It doesn't stop at the edge of the parent: a first child moving up goes to the end of its parent's previous sibling's children, and a last child moving down becomes the first child of its parent's next sibling. A block with nowhere to go stays. [Issue #2190](https://github.com/codekiln/logseq-gardener/issues/2190) says a block at the first or last sibling stays; Logseq's code says otherwise, and this change follows the code.

Neovim's `Alt+k` and `Alt+j` already copy that function in `move_block` in `lua/lsg/outline.lua`.

## Goals / Non-Goals

**Goals:**

- A person reorders an outline in the browser with Logseq's keys, and the buffer changes as Neovim's `Alt+k` and `Alt+j` would change it.
- The editor stays open on the moved block, with the cursor where it was.

**Non-Goals:**

- Moving several selected blocks at once. The live view selects no blocks yet.
- Moving the Neovim keys onto a server command. As with Tab, that is its own change.

## Decisions

### Two new actions on the edit request

`/_lsg/live/edit` takes `action: "move-up"` and `action: "move-down"`, with the editor's text as `content`, so text typed before the key lands in the same edit and the same undo step. Alternative considered: a separate endpoint. Rejected: the edit request already carries the page version, the confirmation and the next block's line, and Tab uses it.

### `lsg lsp` moves the block as `move_block` does

`blocks::plan` gains `Action::Move { up }`, a port of `move_block` for one block: the block's lines with its children, without the blank lines after it, swap with the sibling's; a first child moving up goes after the last line of its parent's previous sibling; a last child moving down goes after the head of its parent's next sibling, before that sibling's first child. The block keeps its indentation in every case, as in the Lua and in Logseq, where the moved block keeps its level. A block with nowhere to go gives the page unchanged, and the server answers `landed` at once without asking Neovim, as Tab on the first block does.

### The keys follow the platform

The browser treats `metaKey` as Logseq's `mod` when `navigator.platform` or `navigator.userAgentData.platform` names a Mac, and `altKey` otherwise, as Logseq picks its binding per platform. Both need Shift. On macOS `Alt+Shift+Up` keeps its text-selection meaning.

### Logseq parity rule

The keys move blocks within one page and decide no page `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The browser or the operating system may claim the keys first, such as a window manager's `Alt+Shift+Up` on Linux.] → The keys are Logseq's, so a Logseq user has already met the same clash; Neovim's `Alt+k` and `Alt+j` remain.
- [A move waits for Neovim and the redraw before the editor reopens, so keys pressed in that moment go nowhere.] → The same limit as Tab, recorded in #2167's design.

## Migration Plan

No migration.
