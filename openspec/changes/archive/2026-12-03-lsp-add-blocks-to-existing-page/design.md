## Context

`lsg lsp` offers `Turn into the page <name>` on a block with nested blocks since [PR #702 — turn a block into a page](https://github.com/codekiln/logseq-gardener/pull/702). `GardenIndex::block_page` plans the change, and it plans nothing when a file answers to the block's name. That change's [design.md](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-12-03-lsp-turn-block-into-page/design.md) left the page with a file for later, with two reasons: the edit lands at the end of a file the editor may hold in another state, and the action's title has to say that it adds to a page.

The Logseq plugin [hyrijk/logseq-plugin-block-to-page](https://github.com/hyrijk/logseq-plugin-block-to-page) handles a page that exists. Its [`index.ts`](https://github.com/hyrijk/logseq-plugin-block-to-page/blob/master/index.ts) reads the page's last block, moves each child after it at the top level, and removes that last block when it holds no text.

Since [PR #724 — merge two pages when a rename targets the title of another page](https://github.com/codekiln/logseq-gardener/pull/724), `append` in `index/rename.rs` builds the replacement that adds blocks to the end of a document, and the index holds the unsaved text of each open buffer.

## Goals / Non-Goals

**Goals:**

- Move a block's nested blocks to the end of a page or journal that has a file and leave a link to it.
- Tell the person, in the menu, that the action adds to a page they already have.

**Non-Goals:**

- Choose where in the page the blocks go, such as under a heading.
- Show the page that received the blocks after the action.

## Decisions

### One plan with an optional edit to the page's file

`BlockPage` gains `append`, the replacement in the page's document. It is set for a page with a file, where `path` is that file and `name` is the page's title. For a page without a file it is `None` and the plan is what it was. The server reads the field to choose between a `create` with an insert and one text edit. The name rules, the indentation rule and the edits to the block's document are shared, so one query serves both.

### The name resolves as a link would

`GardenIndex::page_id` already says what a link with that name leads to: one document by title or alias in any letter case, a journal by its date, several documents, or none. The plan follows it, so the blocks go to the page that the link the action writes leads to. The link keeps the name as the first line writes it, and the action's title shows the page's own title, so `- agrume` becomes `- [[agrume]]` under `Add to the page Citrus`.

A name that several files answer to gets no plan, because the link would lead to no single page. A name that leads to the block's own document gets no plan, because the blocks would move within one document and the two edits could overlap.

### The blocks go after the page's last line

`append` from the merge of two pages gives the insert: after a line break when the last line has none, after an empty line when the page holds only properties, and with the line break at the end of the file kept or left out as it was. When the page's last line with text is `-` at the top level, the nested blocks take its place, as the plugin removes an empty last block. A page that Logseq created and nobody wrote in holds that one bullet.

### The title says `Add to`

`Add to the page <title>` and `Add to the journal <title>` take the place of `Turn into …` when the page has a file. A person who meant a new page sees in the menu that the name is taken. The kind stays `refactor.extract`, so the `only` list and the advertised kinds are unchanged.

### The edit to the page's file comes first

The workspace edit holds a text edit to the page's file and then the text edit to the requested document, both with a null version, as the action for a page without a file orders its changes. The server takes the end of the page from the index, which holds the buffer's unsaved text when the editor has the page open.

## Risks / Trade-offs

- [Another program changed the page's file and the editor has not reported it, so the insert lands before the file's new end] → The server reads a changed file as soon as the editor reports it, and the same holds for every edit a rename sends. `u` in both buffers takes the change back.
- [The person writes the block's page and never writes the other buffer, so the nested blocks are in no file] → The how-to says to run `:wall`, and Neovim asks about the unsaved buffer on exit.
- [A block named after an existing page got no action before and now gets one that changes another file] → The title names the page and says `Add to`.

## Resolved Questions

### 1 - Is the action a second one or the same one with another title?

The same plan and the same kind with another title. A block gets one of the two, never both, since a name either has a file or has none.

### 2 - Where do the blocks go in the page?

After its last block, at the top level, as the Logseq plugin moves them.

### 3 - How long does the request take on the encode garden?

With a release build on the encode garden's 10,724 pages and journals, 2,000 requests with the cursor on random blocks that have nested blocks took 0.14 ms at the median and 0.72 ms at the 95th percentile. Of them, 186 offered `Add to the page …`, and those took 0.15 ms at the median, 2.9 ms at the 95th percentile and 3.5 ms at most. The epic's target is 100 ms.

## Open Questions

None.
