## ADDED Requirements

### Requirement: Edit a page's linked references in a split

`<localleader>L` and `:Lsg linked` SHALL open the current page's linked references in a split below the page, as Logseq 0.10.15 lists a page's linked references below it, grouped by page, each block under its parent blocks and with its children, and edits each block in place ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L189-L245)). The key SHALL be buffer-local, with a which-key name. When a window already shows the page's view, the key SHALL move to that window instead of opening another. `gr` SHALL stay LazyVim's references picker.

The view SHALL start with a title line that gives the page's title and the number of blocks that name it, such as `# Apple · 3 Linked References`. Each block SHALL show under a `## ` line with its page's title and its nearest parent blocks, then its lines and all its children's lines as its page holds them, less the block's own indentation. The blocks SHALL come in the order `lsg.linkedReferences` gives. A page with no linked references SHALL open no split and SHALL say so.

`:w` in the view SHALL save each block whose lines changed to its own page, its indentation put back, as `\qe` saves a query's results. `:w` SHALL save nothing and say why when a title line changed, when a page changed after the view showed it, or when a page holds unsaved edits. After a save, the view SHALL ask again and show the blocks that name the page now. `<CR>` SHALL open the page of the line under the cursor at that line.

Which pages count as linked references is decided by `lsg.linkedReferences` in the `language-server` capability; this requirement only shows them.

#### Scenario: Open a page's linked references

- **WHEN** the person presses `\L` on a page that a journal block and a nested block of another page link, the nested block with a child
- **THEN** a split opens below the page with the title line, the journal's block, then the other block under its page and parent with its child, and the page stays in its window

#### Scenario: Save an edited block

- **WHEN** the person changes a block's line and adds a child to it in the view, then runs `:w`
- **THEN** the block's own page holds the changed line and the new child at the block's indentation, and the view is no longer modified

#### Scenario: A block that no longer links the page leaves

- **WHEN** the person removes the link from a block in the view and runs `:w`
- **THEN** the block's page is saved, and the view shows one fewer linked reference

#### Scenario: A changed title is refused

- **WHEN** the person changes a `## ` line in the view and runs `:w`
- **THEN** no file is written, the message names the line, and the view stays modified

#### Scenario: The key again goes to the open view

- **WHEN** the view is open in a split and the person presses `\L` again in the page's window
- **THEN** the cursor moves to the view's window and no new window opens
