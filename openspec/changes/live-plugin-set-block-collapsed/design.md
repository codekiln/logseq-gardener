**Decision:** The live host gains `setBlockCollapsed(block, flag)`, named as Logseq names it rather than `setCollapsed` as the issue sketched, so a ported plugin reads the same with `host.` in front, as the property calls and `moveBlock` do. It reads the block with `text`, works out the fold, and posts the arrow's fold request, `POST /_lsg/live/fold`, with the name `text` returned. `lsg lsp`'s fold edit now leaves a block without children open, as Logseq's `collapse-block!` does. Nothing here waits on codekiln.

## Context

The live view writes a fold through `POST /_lsg/live/fold` (archived change `2026-12-31-live-view-fold-collapsed`): `lsg lsp` adds `collapsed:: true` after the block's properties or removes the `collapsed::` line, sends it as a `workspace/applyEdit`, and settles it as a text edit. The route names a block by its line in the page's latest version and answers `stale` for any older version; unlike the edit route it doesn't follow names.

Logseq 0.10.15, read at the `0.10.15` tag:

- `set_block_collapsed` ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L728-L739)) turns a string or boolean `opts` into `{:flag opts}`, reads `'toggle'` as the opposite of `:block/collapsed?`, and otherwise takes `(boolean flag)`, so any truthy value folds and `undefined` unfolds. A true flag calls `collapse-block!`, a false one `expand-block!`, and the call returns nothing.
- `collapse-block!` folds only a block that `collapsable?` accepts: one with children, a query block, or, with `:outliner/block-title-collapse-enabled?`, a block with a title and body ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3395-L3504)). So on a block with no children the call changes nothing. `expand-block!` always writes `collapsed? false`, which removes the line.

This check reads Logseq's code at the tag; no headless check of the desktop app exists for plugin calls.

## Goals / Non-Goals

**Goals:**

- A plugin folds, unfolds or toggles one block as the arrow would, and the buffer gains or loses `collapsed:: true`, unsaved.
- The call settles as `edit` does, so a plugin author learns one pattern.
- A block without children stays open, as in Logseq.

**Non-Goals:**

- Folding a query block without children, or following `:outliner/block-title-collapse-enabled?`. The live view's arrow and keys don't fold these either; they can come in their own issue for every fold path at once.
- Folding several blocks in one call. Logseq's API takes one block.
- Closing Neovim's own fold. As for the arrow, Neovim folds the block when it reads the page again.

## Decisions

### Read with `text`, then send the fold request

`text` follows a name from an older version to the page's latest one and resolves a `uuid`, which the fold route can't do. The fold request then names the block with the line and version `text` returned, so a change between the read and the fold settles `stale` instead of folding the wrong block. The read also gives the block's current `collapsed::` line for `'toggle'`, as Logseq reads `:block/collapsed?` from its database rather than from what the page shows.

Alternative considered: compute the text in the browser and send it with `edit`, as the property calls do. Rejected: the issue asks for the fold request so the edit lives in `lsg lsp`, where the arrow's and the keys' folds are built.

### No children, no fold, in `lsg lsp`

`blocks::fold_all` skips a block without children when it folds. The browser can't tell from a block's name whether the block has children in the page's latest version, but the server reads the buffer. The arrow and the keys already filter such blocks in the browser, so a person sees no change. A fold that changes nothing answers `landed` at once, as a fold the file already holds does, and the promise settles `landed` as Logseq returns without an error.

### Results

The call settles with `{ landed: true, block }`, where `block` keeps a `uuid` the plugin passed, or with `{ landed: false, reason }` as `edit` does. Logseq's returns nothing, so the extra result costs a ported plugin nothing. A page no editor has open answers `closed`, which settles `stale`, as `edit` settles it.

### Only in the live view

The call comes through the host's `extend`, as `moveBlock` does, so a published site's host has no `setBlockCollapsed` and `published-plugin-host` doesn't change.

### Logseq parity rule

This changes one line of one block and decides no page that `lsg` knows, so the page cases of `.claude/rules/logseq-parity.md` don't apply.

## Risks / Trade-offs

- [A query block without children folds in Logseq and not here.] → The same holds for the arrow and the keys today; the reference says so.
- [The read before the fold is one extra local request.] → A plugin folds blocks now and then; the request is local.

## Migration Plan

No migration. Existing plugins see one new member.
