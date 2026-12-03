## ADDED Requirements

### Requirement: A rename that merges two pages deletes the renamed page's file

For a plan that merges two pages, the `WorkspaceEdit` SHALL hold one `DeleteFile` operation for the renamed page's file, with `ignoreIfNotExists` true, and no text edit for that file. The text edit that adds the blocks to the other page SHALL carry the version of an open buffer of that page, and SHALL count positions in that buffer's text. The server SHALL answer with an error that names `workspace.workspaceEdit.resourceOperations` and `delete` when the plan deletes a file and the client does not list `delete` there.

#### Scenario: Merge a page into an open page

- **WHEN** a client opens `pages/Fruitcake.md` in a copy of `tests/fixtures/lsp-rename-garden/before`, renames `Fruit` to `fruitcake` with `utf-8` or `utf-16` positions and applies the edit
- **THEN** the edit holds one `delete` of `pages/Fruit.md` and no file rename, the edit of `pages/Fruitcake.md` carries version 1, `pages/Fruitcake.md` ends with the blocks of `Fruit` after a block that holds `alias:: Produce, [[Obst]]` and `tags:: [[Food]]`, `pages/Recipes.md` writes `[[Fruitcake]]` and `#Fruitcake`, and `pages/Fruit___Apple.md` keeps its file name

#### Scenario: A client that deletes no files

- **WHEN** a client that lists `create` and `rename` and no `delete` resource operation renames `Fruit` to `Fruitcake`, and then the name `Food`, which no file answers to, to `fruitcake`
- **THEN** the first answer is an error that names `delete`, the second is an edit with text edits only, and the garden's files are unchanged

### Requirement: Neovim merges two pages

`mise run lsp:nvim-check` SHALL rename the page of `pages/multi word.md` in its copy of the fixture garden to `pear tart` with `vim.lsp.buf.rename`, and SHALL fail unless `pages/multi word.md` is gone and, after `:wall`, `pages/Pear tart.md` holds the block of `multi word` and `pages/Recipes.md` writes `#[[Pear tart]]`.

#### Scenario: The check merges two pages

- **WHEN** a developer runs `mise run lsp:nvim-check`
- **THEN** the output reports the merge and the task exits with status 0

## MODIFIED Requirements

### Requirement: Refuse a rename with an error

The server SHALL answer a refused rename with an error response of code `-32803` whose message states the reason, and with no edit.

#### Scenario: The new name belongs to another page by an alias

- **WHEN** a client renames `Fruitcake` to `malus` in a garden where `pages/Fruit___Apple.md` declares `alias:: Malus`
- **THEN** the answer is an error that names `pages/Fruit___Apple.md`, and the garden's files are unchanged
