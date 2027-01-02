## Decision

`host.insertBatch(block, batch, options)` turns Logseq's tree of `{ content, properties, children }` into a list of blocks with their depths in the browser, and sends them to the live view's server as one `batch` edit. The server places the list where Logseq 0.10.15's `insertBatchBlock` puts the tree, writes it into the Neovim buffer as one edit, and answers with the first new block's line. The host names each top-level block from that line.

Where the tree goes, from Logseq's source:

| Options | Where the tree goes |
|---|---|
| `sibling: true` | after the block and its children, at its level |
| `sibling: true, before: true` | after the block before it, at that block's level: right before the block when it has a sibling above it; after its parent and the parent's children when it is a first child; at the top of the page when it is the page's first block |
| `sibling: false` | the block's first children |
| `sibling` left out | the block's first children when it has children, and after the block otherwise |
| `before` without `sibling` | as if `before` were left out |

## Context

What Logseq 0.10.15 does:

- `insert_batch_block` takes one block or a list. With `before` and `sibling` it swaps the target for the block's `:block/left`, the sibling above it or, for a first child, its parent. It then calls `insert-block-tree-after-target` with `sibling` as given, so `before` alone is never read ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L649-L665)).
- `paste-blocks` reads `sibling?` as given when it is set, `false` or `true`. When the plugin leaves `sibling` out, it is `nil`, and the tree goes in as children when the target has children and as siblings otherwise ([editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2013-L2057)).
- `insert-blocks!` puts children first under the target, and forces `sibling?` to `false` when the target is a page, which is where the first block's `:block/left` leads ([core.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L534-L560)).
- `block-tree->blocks` writes each block's `properties` with `insert-properties`, which writes a list value as page references joined by `, ` ([property.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L318-L334)). The plugin's keys arrive as keywords, so `insert-property` only lower-cases them: a key with a space, such as `Due Date`, becomes `due date::`, which Logseq's parser doesn't read as a property.
- Without `keepUUID`, `paste-block-cleanup` removes the first `id::` line of every block ([editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1974-L1996)). With it, `insert_batch_block` first throws when an `id` is not a UUID or already names a block ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L649-L665)).
- The call answers `nil`.

The issue asked what `before` does without `sibling`: Logseq reads `before` only together with `sibling`, so alone it changes nothing. I checked this in Logseq's source at the `0.10.15` tag, not in the app.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's `insertBatchBlock` call works with the same arguments in the live view and puts the tree in the same place.
- The tree is one edit, so one undo in Neovim removes all of it.

**Non-Goals:**

- A batch on another page, or on a page name instead of a block. Logseq's call takes only a block uuid.
- `insertBatchBlock` in a published site, which can't edit.
- Logseq's handling of a block whose `content` holds several blocks, where it keeps only the first. The live view writes `content` as `host.insert` writes it.
- Copying a numbered list's `logseq.order-list-type` onto the new blocks, which Logseq does when the target is in a numbered list. `host.insert` doesn't copy it either; both can gain it together.

## Decisions

### Flatten the tree in the browser, place it on the server

The browser already writes property lines for `host.upsertBlockProperty` with `writeProperty`, so it writes each block's properties the same way and sends plain text with a depth. The server owns placement, because only it reads the buffer as it is now, and it places the blocks as `host.insert` places one: children take the indentation of the block's existing children, or one tab more, and each depth adds a tab. The alternative, sending the nested tree to Rust, would repeat the property writer in Rust for no gain.

### Follow Logseq when `sibling` is left out

Logseq treats a missing `sibling` differently from `sibling: false`. The host sends `auto` for a missing or `null` `sibling`, and the server decides from the buffer whether the block has children. A plugin written for Logseq then puts its tree where it would in Logseq.

### Follow Logseq's `before` for a first child

With `sibling` and `before`, Logseq puts the tree after "the block before" the named one. For a first child that is the parent, so the tree lands after the parent and all its children, at the parent's level. This surprises, but a plugin written for Logseq gets the same page in both, which is what parity means here. For the page's first block the tree goes to the top of the page, as Logseq's page target does.

### Write a key's spaces as `-`

Logseq writes `Due Date` as `due date::`, a line no parser reads as a property, so the plugin's property is lost. The live view writes `due-date::`, the key Logseq's parser makes of `Due_Date`, so the property works. This is the one place the call differs on purpose from Logseq.

### Check the tree's shape on the server

The server refuses a `batch` edit whose first block isn't at the top or whose block sits more than one level below the one before, since those depths make no outline. The browser never sends one, but the server takes edits from anything that holds the view's token.

### Check ids on the server

With `keepUUID`, the host refuses a kept `id` that is not a UUID, as Logseq throws. The server refuses the edit, and Neovim gets no request, when an `id` in the batch is already on the page or appears twice in the batch. The host settles `{ landed: false, reason: "refused" }`. Logseq checks the whole graph; the live view checks the page it edits, as the issue asks, because the server reads the page from the buffer and the rest of the graph only from the saved files. Without `keepUUID`, the host drops `id` from `properties` and the first `id::` line from `content`. The server skips `id::` lines inside code fences.

### Answer with each top-level block's name

Logseq answers `nil`. `lsg`'s block calls settle with `{ landed, block }`, so `insertBatch` settles with `{ landed: true, blocks }`, one name for each top-level block, with its `uuid` when `keepUUID` kept an `id`. The server answers with the first new block's line, and the host counts each block's lines from there, since each line of `content` becomes one line in the buffer.

## Risks / Trade-offs

- [A large tree is one request] → The edit body has the same size limit as other edits; a tree past it is refused.
- [The id check misses a block on another page] → The reference page says the check covers the shown page.

## Migration Plan

None. The call is new.
