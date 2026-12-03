## Context

`GardenIndex::rename_page` plans a page rename as a `RenamePlan`: text replacements per file and file renames. `lsg lsp` turns the plan into one `WorkspaceEdit`. A new name that another page answers to is refused today with `NameTaken`.

Logseq merges in that case. In [`rename!` in `src/main/frontend/handler/page.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L618), a new name that differs from the old one by more than letter case and that a page already has calls [`merge-pages!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L568), and `rename-namespace-pages!` is not called. `merge-pages!` does this:

- It sets the page of every block of the renamed page to the other page, and places the renamed page's first block after the other page's last top-level block.
- It rewrites the references with the other page's title as that page writes it, `get-page-original-name`, where a plain rename writes the name as typed.
- It deletes the renamed page and shows the other page.

`rename-nested-pages` runs after either branch, so a page whose title holds `[[old]]` follows.

## Goals / Non-Goals

**Goals:**

- Merge two pages from Neovim with the rename the person already uses, `grn` or `<leader>cr`.
- Leave every line of the renamed page in the garden after the merge.

**Non-Goals:**

- Ask for confirmation before a merge. A rename request carries one answer, the edit.
- Add the renamed page's aliases to the other page's `alias::` line.
- Merge a journal into a page, or a page into a journal.

## Decisions

### A merge happens when the new name is the title of one other page

`merge_target` reads the new name as a merge when one file other than the renamed page's answers to it, that file's title equals the name as Logseq compares page names, and neither page is a journal. A name that reaches another page through an alias stays refused: Logseq finds the page to merge into by its name, and an alias is another page's property there. Several files that answer to the name stay refused too.

### The references get the other page's title

Renaming `Fruit` to `crop` in a garden with the page `Crop` writes `[[Crop]]`, as `merge-pages!` does. The typed letter case would change how existing links to `Crop` look beside the rewritten ones.

### Namespace children keep their names

`Names` gains `children`. In a merge it is false, so `Fruit/Apple` stays when `Fruit` merges into `Crop`. Renaming the children would need a merge of each child whose new name exists, and Logseq leaves them. The how-to says to rename each child afterwards.

### The blocks are added with one replacement at the end of the other page's text

`moved_blocks` takes the renamed page's text after its leading properties, with the reference replacements applied, without the empty lines at its start and the white space at its end. `append` writes it at the end of the other page's text: after a line break when the last line has none, after an empty line when the other page holds only properties, and with a line break at the end only when the other page's text ends with one, since Logseq saves a page without one and other editors add it.

The text of an open buffer counts as the file's text for both pages, as in every rename.

### The renamed page's properties become the properties of one block

Logseq keeps the renamed page's properties in its first block, which it stores as a block of the other page. Written to a Markdown file, that block has no bullet, and Logseq then reads its lines as part of the block above. The plan writes the lines as the properties of one block, `- alias:: Produce` with the other lines indented below, ahead of the renamed page's blocks. `title::` is left out, because the page of that title is gone. Every other line stays in the garden, and the person decides which of them belong at the top of the other page.

### The renamed page's file is deleted with a `delete` operation

`DocumentChange` gains `delete`. The server writes `DeleteFile` with `ignoreIfNotExists`, so a buffer that was never written merges too. An editor that does not list `delete` among `workspace.workspaceEdit.resourceOperations` gets an error that names the capability, as a file rename does for `rename`. Neovim lists `create`, `rename` and `delete`.

### A name with no file merges by its references

Renaming `ghost`, which only links name, to the title of a page was refused. It is the smallest merge: the plan replaces the references and deletes nothing.

## Risks / Trade-offs

- [A typed name happens to be the title of another page, and the two merge without a question] → The how-to says to commit before a merge. `git restore` brings the deleted file back, and `u` in each changed buffer brings the old text back until `:wall`.
- [The person closes Neovim without `:wall`, and the renamed page's file is gone while its blocks are in an unsaved buffer] → Neovim asks about unsaved buffers on exit. The same holds for the links of a plain rename.
- [An `alias::` line on a block names no page, so links written with an alias of the renamed page lead to a page without a file after the merge] → The how-to says to write the aliases at the top of the other page. Open question 1 asks whether the plan should do it.

## Resolved Questions

### 1 - Which name do the references get?

The other page's title as that page writes it, as `merge-pages!` does.

### 2 - What happens to namespace children?

They keep their names, as in Logseq.

### 3 - Where do the renamed page's properties go?

Into one block ahead of its blocks, without `title::`.

### 4 - How long does the request take on the encode garden?

With a release build on the encode garden's 10,728 pages and journals, 300 renames of a random linked page to the title of another random page took 8.0 ms at the median, 10.6 ms at the 95th percentile and 27.7 ms at most. Each answer was a merge, and the largest held 373 text edits. The epic's target is 100 ms.

## Open Questions

### 1 - Should a merge add the renamed page's aliases to the other page's `alias::` line?

Today the `alias::` line arrives on a block, where Logseq reads it as a block property. Adding the aliases to the other page would keep links written with them working. It needs an edit of the other page's leading properties, or a new `alias::` line when that page has none. [Issue #723 — Merge two pages when a rename in lsg lsp targets a page that has a file](https://github.com/codekiln/logseq-gardener/issues/723) holds the question.
