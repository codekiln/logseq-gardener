## ADDED Requirements

### Requirement: Move blocks to another page

Logseq 0.10.15 moves a block to another page when a person drags the block's bullet onto a block of that page, such as one open in the right sidebar. The block takes its children, its properties and its `id::` with it, so references to it still work ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2659-L2671), [`dnd.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)).

The `initialize` response SHALL list `lsg.moveBlocks` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument`, `position` or `range`, and `page`, the name of the page that receives the blocks.

- For a position, the server SHALL move the deepest block whose lines hold the position, with its children.
- For a range, it SHALL move each block whose first line starts in the range and whose parent does not, each with its children, in source order. When no block starts in the range, it SHALL move the block that holds the range's start.
- It SHALL take the moved text out of the document, each block with the line break after it, and add it to the end of the receiving page, each block at the top level: every line loses the indentation of its block's first line. An empty bullet that ends the receiving page SHALL give its place to the blocks, as the "Turn into page" action does. The text of each block, its property lines and its `id::` line SHALL stay as they were.
- The page name SHALL lead to a page as `[[` does: a title or an alias leads to the page's file, a journal's title to the journal, and a name with outer `[[` and `]]` to the name inside them. A page or journal without a file SHALL get the file Logseq would create for the name, holding the moved blocks.

The server SHALL send one `workspace/applyEdit` that creates the receiving file when it has none and changes both documents, labelled with the title, carrying each open buffer's version and using the negotiated position encoding. It SHALL answer with `name`, the receiving page's title, `uri`, `created`, `blocks`, the number of blocks moved, and `title`: `Move the block to Fruit`, or `Move 2 blocks to Fruit`.

Of the page cases of the Logseq parity rule, the command receives blocks on a page with a file, on a page that only links, tags or a property value name, which has no file and so gets one, through an alias, on a namespace parent with no file, on a journal with or without a file, and through a name in another letter case. A page hidden by `public:: false` or `:hidden` still takes blocks, as Logseq's drag does. A property key's page and a built-in page such as `TODO` have no file, so they get one, as Logseq writes a file for any page that gets a block.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.moveBlocks`

#### Scenario: Move a block with its children to a page with a file

- **WHEN** a client runs `lsg.moveBlocks` at `- Peel four` in `pages/Recipes.md` with page `fruit` and applies the edit
- **THEN** `pages/Recipes.md` no longer holds `- Peel four` or the embed under it, `pages/Fruit.md` ends with `- Peel four [[Malus]] from the cellar.` at the top level and the embed one level under it, and the answer's title is `Move the block to Fruit`

#### Scenario: Move through an alias

- **WHEN** a client runs the command at `- Ideas` with page `Pyrus`
- **THEN** the blocks go to the end of `pages/Fruit___Pear.md`

#### Scenario: Move two blocks to a new page

- **WHEN** a client runs the command on a range over `- Pear tart` and `- Ideas` with page `Kitchen/Later`
- **THEN** the edit creates `pages/Kitchen___Later.md` holding both blocks with their children, `pages/Recipes.md` keeps only `- Apple cake` and its children after its page properties, and the answer holds `created` true, `blocks` 2 and the title `Move 2 blocks to Kitchen/Later`

#### Scenario: Move to a journal without a file

- **WHEN** a client runs the command at `- Ideas` with page `Jan 5th, 2026`
- **THEN** the edit creates `journals/2026_01_05.md` holding `- Ideas` and its children

#### Scenario: A block keeps its id

- **WHEN** a client moves a block that has an `id::` line to another page
- **THEN** the receiving page holds the block's `id::` line under its first line, unchanged

### Requirement: Refuse a move with a reason

The server SHALL answer `lsg.moveBlocks` with an error, send no `workspace/applyEdit`, and send a `window/showMessage` warning that holds the reason, when the position or range holds no block, such as on the page properties above the first block, when the page name is empty, when the name leads to the page that holds the blocks, when several files answer to the name, and when it makes no file name. For a document outside the garden or a missing argument, it SHALL answer with an error and send no edit.

#### Scenario: Move to the same page

- **WHEN** a client runs the command at `- Ideas` in `pages/Recipes.md` with page `recipes`
- **THEN** the server answers with an error, sends a warning that says the block is already on Recipes, and sends no edit

#### Scenario: Above the first block

- **WHEN** a client runs the command on the line `type:: [[Category]]` of `pages/Recipes.md`
- **THEN** the server answers with an error, sends a warning that says no block is there, and sends no edit
