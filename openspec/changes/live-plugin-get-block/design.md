## Decision

The four calls each ask `GET /_lsg/live/block-tree` once. The server finds the block by its uuid in the garden index, which holds each open Neovim buffer's unsaved text, or by a name's line on the page the view shows, and answers `{ block, previous, next }`: the block with its children, and the blocks before and after it at the same level. The browser shapes each call's answer from that one reply.

## Context

- Logseq 0.10.15's `get_block` answers the block with that uuid anywhere in the graph, `null` for a page's uuid. Without `includeChildren` its `children` lists each child as `["uuid", <uuid>]`; with it, `children` holds the nested blocks.
- `get_block_properties` answers the block's properties with camel-case keys.
- `get_previous_sibling_block` answers the block's left sibling, or `null` when it is its parent's first child. `get_next_sibling_block` answers the right sibling, or `null`. A page's pre-block, the text before its first bullet, counts as a sibling in Logseq.
- `lsg` gives a block a uuid only when its file writes `id::`. The garden index maps each `id::` to its document, as the `((` menu and `host.openInSidebar` use it.
- `pages::tree` already builds a page's blocks in the shape `host.getPageBlocksTree` answers, with lines only for the page the view shows.

## Goals / Non-Goals

**Goals:**

- A plugin reads any block with an `id::` in the garden, with unsaved Neovim text, and its neighbors.
- A block on the page the view shows comes back with a name the editing calls accept.

**Non-Goals:**

- Giving every block a uuid. Logseq does; `lsg` would have to write `id::` lines into files to do the same.
- Logseq's database id argument. `lsg` has no database ids.
- `getCurrentBlock`-style calls; `host.currentBlock` exists already.

The parity rule's page cases don't apply: these calls find blocks, and a block exists only in a file, so a page with no file, an alias, a namespace parent or a journal without a file has no block to find.

## Decisions

- **One route for the four calls.** Each call needs the block's place in its page's tree, so one answer holds the block and its neighbors. Alternative: a route per call. That repeats the lookup four times on the server.
- **Find a uuid through the index.** `index.block(uuid)` names the document; the server then reads the shown buffer when the live view shows that page, so the names carry lines, and the index's text otherwise. Lower case matches, as Logseq reads uuids.
- **A name without a uuid follows its line.** A name from `getPageBlocksTree` or `currentBlock` on the shown page carries a line and a version; the server follows it to the latest version, as `host.text` does, and answers `null` when a change touched the block.
- **Shallow children as `["uuid", uuid]`.** This is Logseq's shape. A child without `id::` lists `null` as its uuid, so a plugin still counts the children.
- **The siblings come without children.** Logseq's sibling calls answer a pulled entity, which lists no children; `lsg` lists them shallow, as `getBlock` without `includeChildren` does, so each answer has one shape.
- **`page` holds `{ name, originalName }`.** Logseq's block holds `page: { id }`, a database id; a name lets the plugin call `getPage`.
- **Add the calls through `extend`.** The published site's host is at its size budget, and these calls exist only in the live view.

## Risks / Trade-offs

- [Two blocks write the same `id::`] → the index names one of them, as the `((` menu does; Logseq would also find only one.
- [A block with no `id::` can't be found by uuid] → The docs say so, and a name from the shown page still works.
