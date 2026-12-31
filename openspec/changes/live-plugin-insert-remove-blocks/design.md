**Decision:** The live plugin host gains `host.insert({ block, content, sibling, before })` and `host.remove({ block })`. Each posts the existing `/_lsg/live/edit` request with a new `action`, `insert` or `remove`; `lsg lsp` computes the page's new text in two new functions beside `blocks::plan` and `blocks::join`, sends it to Neovim as one `workspace/applyEdit`, and settles the promise from Neovim's next change, as `host.edit` does. The new block goes where Logseq 0.10.15's `insertBlock` puts it, and `remove` takes the children with the block, as `removeBlock` does.

## Context

The live plugin host ([`archive/2026-12-30-live-plugin-host-api/design.md`](../archive/2026-12-30-live-plugin-host-api/design.md)) gives a plugin `host.block`, `host.text` and `host.edit`. `edit` resolves a block name to its line, posts `/_lsg/live/edit`, and settles with `{ landed: true, block }` or `{ landed: false, reason }` once Neovim's next change shows whether the text is there. That design left insert and remove until `edit` had shown how edits are confirmed.

[Issue #2167](https://github.com/codekiln/logseq-gardener/issues/2167) ([`archive/2026-12-31-live-view-outline-keys/design.md`](../archive/2026-12-31-live-view-outline-keys/design.md)) gave the request an `action` for Enter, Tab and Shift+Tab, and [Issue #2191](https://github.com/codekiln/logseq-gardener/issues/2191) added Backspace and Delete. Each action becomes one `TextEdit` over the lines that differ; the pending edit keeps the text it wrote and its first line, follows that line through Neovim's changes, and lands when the buffer holds the text there.

Logseq 0.10.15, read at the `0.10.15` tag:

- `insertBlock(srcBlock, content, { sibling, before })` ([`api.cljs` `insert_block`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L603-L646), [`editor.cljs` `api-insert-new-block!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs)) places the new block by its two flags, both `false` when left out:
  - `sibling: true`: the next sibling, after the block's children.
  - `sibling: true, before: true`: the previous sibling, right before the block.
  - neither: the last child.
  - `before: true` alone: the first child; with no children, the only child.
- `insertBlock` doesn't change the block it inserts under. Its other options, `focus`, `customUUID`, `properties`, `isPageBlock` and a page name in place of a block, are left out here (see Non-Goals).
- `removeBlock(srcBlock)` ([`api.cljs` `remove_block`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L668-L673)) calls `delete-block-aux!` with `includeChildren true`: the block goes with all its children.

## Goals / Non-Goals

**Goals:**

- A plugin adds a block in each place Logseq's `insertBlock` can, and removes a block with its children, in the Neovim buffer, unsaved.
- Each member settles the way `host.edit` does, so a plugin author learns one pattern for all three.
- A removal Neovim drops is never reported as landed.

**Non-Goals:**

- `insertBlock`'s `properties` and `customUUID` options. `content` may carry property lines, `id::` included, as `host.edit`'s content does.
- Inserting into a page by its name, or into an empty page. A plugin inserts next to a block it can name.
- `insertBatchBlock`, which adds a tree of blocks in one call. A plugin can insert one block, then another under the name it gets back.
- Opening the browser's block editor on the new block, which `insertBlock` does with `focus`. A plugin's edit doesn't move the person's cursor.
- Expanding a collapsed block a child is inserted under. `insertBlock` leaves the block as it was.

## Decisions

### Two members beside `edit`, named for what they do

`host.insert` and `host.remove` take one object, as `host.edit` does, with the block's name under `block`. They follow `edit`'s short names rather than Logseq's `insertBlock` and `removeBlock`, because the host has no `getBlock` or `updateBlock` to sit beside; the Plugin Host API reference maps each to Logseq's method. The host API stays at version `1`, since each member is new and a published page lacks it, so a plugin tests for it as it tests for `edit`.

Alternative considered: give `host.edit` an `action` option, as the request has. Rejected: `edit({ block, content, action: 'remove' })` would take a `content` it ignores, and a plugin author reading `insert` or `remove` in code knows what it does.

### Follow Logseq's defaults, including a child when no flag is given

`insertBlock` with no options adds the last child, and plugins written for Logseq rely on that. `host.insert` does the same, so a plugin that ports `insertBlock(uuid, text)` to `host.insert({ block, content: text })` puts the block in the same place.

### One request with two new actions, computed beside `plan`

`/_lsg/live/edit` takes `action: "insert"` with `content`, `sibling` and `before`, and `action: "remove"`. `blocks::insert` and `blocks::remove` compute the new page text and stay out of `blocks::plan`, as `blocks::join` does, so that the move edits of [Issue #2190](https://github.com/codekiln/logseq-gardener/issues/2190), which change `plan` at the same time, merge cleanly. The new block's indent is a child's existing indent when the block has children, and one tab more than the block's otherwise, as Logseq writes and as Tab does. An inserted sibling after the block goes after its children and before any blank lines that end them, as Enter's new block does.

### `insert` names the new block

`insert` settles with `{ landed: true, block }`, where `block` names the new block at its line in the page version that holds it, so the plugin can edit it, insert under it or remove it next. `uuid` is the `id::` value when `content` carries one, and `null` otherwise. `remove` settles with `{ landed: true }`, since no block is left to name; Logseq's `removeBlock` returns nothing.

### Confirm a removal by the line that follows it

An edit lands when the buffer holds the text the edit wrote, starting at the edit's first line. A removal writes no text, so that check passed on any change, even one where Neovim dropped the removal. When an edit only removes lines, the pending edit instead checks for the first line after the removed ones, or, when the removal reaches the end of the page, checks that the line before them now ends the page. This changes no edit sent to Neovim, only what confirms it, and applies to every edit that only removes lines, including Backspace on the page's first block.

### Logseq parity rule

These members change blocks inside one page and decide no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply. A reference in inserted content makes a page as any typed reference does.

## Risks / Trade-offs

- [A removal of a block whose following line has the same text, such as two identical empty blocks, is confirmed even if Neovim dropped it.] → The buffer then looks the same either way, so the plugin's view of it holds.
- [Another session changes `blocks.rs`, `mod.rs` and `http.rs` for Issue #2190 at the same time.] → The new functions and actions sit apart from `plan`, and the branch merges `main` before it merges.
- [A plugin that ports `insertBlock` with `properties` loses them silently.] → The reference says to write property lines into `content`.

## Migration Plan

No migration. Existing plugins see two new members and nothing else changes.
