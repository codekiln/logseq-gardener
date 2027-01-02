## Decision

`host.moveBlock(src, target, { before, children })` sends the live view's `drop` edit, the one a drag of a block's bullet sends ([Issue #2444 · Drag a block by its bullet to another place on the page](https://github.com/codekiln/logseq-gardener/issues/2444)). `before` becomes `top`, `children` becomes `nested`, and no option becomes `sibling`, as Logseq's `move_block` turns them into `:top`, `:nested` and no place. The server follows both names to the page's latest version, moves the block with its children in one edit, and answers with the moved block's new name.

## Context

What Logseq 0.10.15 does:

- `move_block` turns `before` into `:top`, `children` into `:nested`, and neither into `nil`, with `before` winning when both are given, and calls `dnd/move-blocks` with the source block and the target block. It answers `nil` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L686-L700)).
- `move-blocks` with `:top` checks whether the target is the first child of its parent. If it is, the blocks move to the parent as its first child. If it isn't, they move after the target's left sibling, at the sibling's level. Both put the block right before the target, at its level. With `:nested` the blocks become the target's first children, and with no place they go after the target and its children, at its level ([dnd.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)).
- `outliner-core/move-blocks` does nothing when the target is one of the moved blocks or inside one.
- When either uuid finds no block, `move-blocks` gets `nil` and does nothing.

So `before` on a target that is not the first block in its list still puts the block right before the target, which is what `lsg`'s `top` already does for any target. A drag sends `top` only for a first block, as Logseq's drag does, but the server's `top` already puts the block right before any target, so it needs no change. I checked this in Logseq's source at the `0.10.15` tag, not in the app.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's `moveBlock` calls work with the same arguments and put the block in the same place.
- One move is one edit, so one undo in Neovim puts the block and its children back.

**Non-Goals:**

- Moving a block to another page. It waits for dropping a block on another page, which the epic lists as still left out.
- A `moveBlock` in a published site, which can't edit.

## Decisions

### Send the drag's edit

The `drop` edit already moves blocks with their children, keeps fenced lines as they are, refuses a target inside the moved block and lands as one `workspace/applyEdit`. Reusing it keeps one implementation of Logseq's move for the drag and for plugins. The alternative, a remove and an insert, would be two undo steps and would copy the children's text through the browser.

### Follow both names

`host.edit` and `host.insert` follow a block name without a uuid from an older version to the latest one, so a plugin can hold names while the person types elsewhere. A move takes two names, which can come from different versions, such as one from an earlier `host.insert` and one read now. The request carries the target's version as `target_version`, and the server follows the target's line as it follows the block's, answering `stale` when either name is. `host.remove` refuses to follow because following doesn't protect the children it deletes; a move deletes nothing, and children added since move along, as they would in Logseq.

### Warn for a block the page doesn't show

The host finds a uuid's line in the page the browser shows. A uuid the page doesn't hold is on another page or nowhere, and the host can't tell which without asking the server. Either way the call moves nothing, settles with `{ landed: false, reason: "refused" }`, and logs a warning under the plugin's id, so the plugin's author sees why.

### Answer with the moved block's name

Logseq answers `nil`, and a plugin written for Logseq ignores the answer. `lsg`'s other block calls settle with `{ landed, block }` or `{ landed: false, reason }`, so a plugin can tell a stale name from a move, and `moveBlock` does the same, naming the moved block at its new line.

## Risks / Trade-offs

- [A move onto the moved block or inside it changes nothing but settles as landed] → Logseq also does nothing without an error; the reference page says so.
- [A plugin holds names across many changes] → Past the versions the server keeps, the call settles `stale`, as the other block calls do.

## Migration Plan

None. The call is new.
