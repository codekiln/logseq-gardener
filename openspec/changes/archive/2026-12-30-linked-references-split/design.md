## Context

Logseq 0.10.15 lists a page's linked references below the page: the blocks of other pages that name it by its title or an alias, grouped by page with journals newest first, the blocks at the top of their page first, each under a breadcrumb of its nearest parents and with its children. You edit each block in place ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L189-L245)).

`lsg` already has the parts. `GardenIndex::reference_blocks` finds and orders those blocks for the Journals view (`\ja`). `\qe` opens a query's results as blocks you edit and save with `:w`, built on `lua/lsg/pages_view.lua`, as is the Journals view. [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md) maps a references panel to a split, and a view of several pages to one buffer that `:w` saves page by page.

## Goals / Non-Goals

**Goals:**

- One key opens the page's linked references beside the page, as Logseq shows them, and you edit them there.
- Saving behaves exactly as in `\qe`: nothing is lost, and a page changed elsewhere is never overwritten.

**Non-Goals:**

- Filters on the linked references, which Logseq offers with its filter button. The audit lists filters as a gap of their own.
- Replacing `gr`. LazyVim users reach for `gr` to jump to a place; the split is for reading and editing.
- Showing the view under the page in the same buffer, as Logseq does. A page's buffer is its file.

## Decisions

**A split below the page, opened by `\L` and `:Lsg linked`.** L for linked, the capital of `\l`, the link key; `\u` already lists unlinked references, so the pair reads as linked and unlinked. The split opens below, where Logseq lists the references. When a window already shows the view, `\L` moves there instead of opening another.

**Each block shows whole, with all its children, as its page holds them.** An editable block must be its exact lines, so `:w` can put them back. Logseq starts a collapsed child folded; the view shows the child's lines with its `collapsed:: true`, and Neovim's folds close it as in the page. When a block that names the page sits inside another block that names it, it shows only inside that one, so no two blocks share a line and a save never meets two edits of the same lines. The count in the title still counts every block that names the page, as Logseq's does.

**The server answers with lines, the editor draws.** `lsg.linkedReferences` takes the page's URI and answers with the page's title, the count, and each block's file, page title, breadcrumb, first line and lines, the same shape `lsg.queryResults` uses. The order and breadcrumbs come from `GardenIndex::reference_blocks`, so the Journals view, the published site and the split agree on which blocks a page's references hold.

**One editable-blocks view for queries and references.** `lua/lsg/query_edit.lua` held the drawing, saving, refusal messages and `<CR>` of the query view. They move to `lua/lsg/blocks_view.lua`, which both views use. Each view gives its title line, how it asks the server, and the words its messages use.

## Risks / Trade-offs

- [A large page, such as a tag on hundreds of journal blocks] → The view shows every block at once, which can be long. Neovim handles long buffers well, and LazyVim's folds and search work in it. Loading more as you scroll, as the Journals view does, can follow if it proves slow.
- [A block saved so that it no longer names the page] → After `:w` the view asks again and the block leaves, as a query's result leaves when it no longer matches.
- [A view open while its page is renamed] → The view keeps asking for the old file and shows no blocks; `\L` on the renamed page opens a new view.
