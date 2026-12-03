## Context

`lsg lsp` answers `textDocument/codeAction` since [PR #697 — create the file of a page from a link to it](https://github.com/codekiln/logseq-gardener/pull/697). Its one action creates a page's file through a workspace edit: a `create` with `ignoreIfExists` and a text edit that writes the file's text. `block_tree` in the SDK gives each block's source range with and without its nested blocks, and `GardenIndex::new_page_path` gives the file Logseq would create for a name.

Logseq has no command of its own that moves a block's children to a new page. The plugin [hyrijk/logseq-plugin-block-to-page](https://github.com/hyrijk/logseq-plugin-block-to-page) adds "Turn into page", and its [`index.ts`](https://github.com/hyrijk/logseq-plugin-block-to-page/blob/master/index.ts) does this:

- It stops for a block without children.
- The page's name is the block's first line, or the name inside a first line that is one `[[link]]`.
- It creates the page when there is none, moves the children to the end of the page, writes the first line as `[[name]]` and removes the block's `collapsed` property.

A code action carries an edit and asks the person nothing, so the page's name has to come from the text, as it does in the plugin.

## Goals / Non-Goals

**Goals:**

- Move a block's nested blocks to a new page and leave a link to it, in one undo step in the block's page.
- Give the new file text that Logseq reads as the same blocks, with their properties and ids.

**Non-Goals:**

- Add the nested blocks to the end of a page that already has a file, as the plugin does.
- Ask for the new page's name in Neovim, through a command that takes an argument.

## Decisions

### The index plans the change, and the server builds the edit

`GardenIndex::block_page` takes a document and a range and gives a `BlockPage`: the page's name, the file, whether it is a journal, the text of the new file and the replacements in the block's document. The server turns it into one code action. The index holds the rules about names and indentation, where unit tests reach them without a server.

### The range picks one block by its own lines

The block is the deepest one whose range holds the start of the requested range. The plan exists only when the whole requested range lies in that block's own lines: its first line, its properties and its continuation lines. A cursor on a property line of the block works, and a selection that reaches into the nested blocks gets no action, because it no longer says which block is meant.

### The name is the first line, without heading marks, task marker and priority

`- ## TODO [#A] Pear tart` names `Pear tart`, and the line becomes `- ## TODO [#A] [[Pear tart]]`. A first line that is one page link names the page inside it and stays as it is. The plugin takes the whole first line, which gives a page named `TODO Pear tart`.

A first line gets no plan when it holds `[`, `]`, `#`, a backquote, `((`, `{{`, `**`, `~~`, `==`, `^^`, `$$`, `::`, `://` or `<`, when it starts with `/`, `>` or `|`, and when it ends with `/`. Each of them would make a link that Logseq reads as something other than a link to that name.

### Only a page without a file

The plan exists when no file answers to the name, the name makes a file name and the index holds no document at the file Logseq would create. The server also leaves the action out when a file with text is at that path on disk. Adding to an existing page needs an edit at the end of a file the editor may hold in another state, and the action's title would have to say that it adds to a page.

### The nested blocks lose the indentation of the first of them

The new file's text is the source from the first nested block to the end of the block, with the first nested line's indentation taken off every line. Tabs and spaces both work. A blank line stays blank. When a line with text is indented less than the first nested block, there is no plan. The text has no line break at its end, as Logseq saves a page.

### The edit to the block's document has up to three replacements

The first replaces the first line's text with the link. The second removes the block's `collapsed::` line, as the plugin removes the property, since a block without children has nothing to collapse. The third removes the nested blocks. Each removal starts at the line break before the text it removes, so the two removals touch and never overlap, which the Language Server Protocol requires of the edits to one document. The block's other properties stay on the block.

### The kind is `refactor.extract`

[PR #697](https://github.com/codekiln/logseq-gardener/pull/697) chose `refactor` for creating a page's file and named `refactor.extract` for this action. The Language Server Protocol orders kinds by their dotted prefix, so a request whose `only` list holds `refactor` takes both actions, and one that holds `refactor.extract` takes only this one. The server's check of the `only` list now follows that order.

## Risks / Trade-offs

- [The person writes the block's page and never writes the new buffer, so the nested blocks are in no file] → The how-to says to run `:wall`. Neovim asks about the unsaved buffer on exit, and `u` in the block's page brings the nested blocks back.
- [A nested block holds an `id::`, and a reference to it elsewhere now leads to the new page] → Logseq finds a block by its id on any page, so the reference still resolves once both files are written.
- [The request parses the document to build the block tree on every code action] → It took 3.2 ms at most on the encode garden's largest pages.

## Resolved Questions

### 1 - Where does the new page's name come from?

From the block's first line, as in the Logseq plugin "Turn into page". A code action cannot ask for a name.

### 2 - What happens to the block's properties?

They stay on the block. Only `collapsed::` goes, because the block has no nested blocks afterwards.

### 3 - How long does the request take on the encode garden?

With a release build on the encode garden's 10,726 pages and journals, 300 requests with the cursor on random blocks that have nested blocks took 0.13 ms at the median and 0.64 ms at the 95th percentile, and 164 of them offered the action. Requests on blocks of the 20 largest pages took at most 3.2 ms. The epic's target is 100 ms.

## Open Questions

None.
