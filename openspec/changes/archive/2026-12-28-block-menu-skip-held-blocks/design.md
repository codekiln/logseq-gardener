## Context

Logseq 0.10.15's `get-matched-blocks` removes from the block search results the block being edited and the blocks `db/get-block-parents` returns for it, up to 99 levels ([editor.cljs#L1655-L1668](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1655-L1668)). It removes them by uuid, so a block with an `id::` is removed as surely as one without.

lsg's index kept each bullet's start and text but not its place in the outline, and `block_candidates` skipped only the cursor's bullet, in the loop over blocks that write no id.

## Goals / Non-Goals

**Goals:**

- The `((` menu never offers the block being typed in or a block above it, as Logseq does.
- Typing after `((` stays as fast as it is now.

**Non-Goals:**

- Leaving out other blocks of the page being typed in. Logseq offers them.

## Decisions

### Keep each bullet's parent in the index

Each `Bullet` keeps the start of its nearest parent that has a bullet, taken from the outline the index already builds when it reads a document. On a request, the index finds the cursor's bullet, follows the parent starts up to the top level, and skips those starts in the cursor's document in both loops: blocks that write an id and blocks that write none. The work per request is one walk up the outline and a set lookup per matching block, so typing stays as fast. Working out the parents from indentation on each request would duplicate the outline code the index already has.

## Risks / Trade-offs

- [Text before the first bullet, such as a page's leading properties or a heading with no dash, has no bullet, so it is never a parent] → The menu already offers no candidate for text without a bullet, so no extra block appears.
