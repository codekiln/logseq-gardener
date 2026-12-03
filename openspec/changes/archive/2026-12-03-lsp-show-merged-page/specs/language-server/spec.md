## ADDED Requirements

### Requirement: Show the page that received the blocks after a merge

When the server answers `textDocument/rename` with a merge, the request names the document of the renamed page, and the client supports `window/showDocument`, the server SHALL send `window/showDocument` with the `uri` of the page that received the blocks and `takeFocus` set. A rename that merges nothing, a merge asked for from another document and a client without `window/showDocument` support SHALL get no such request.

#### Scenario: The editor deletes the file and closes the document

- **WHEN** a client opens `pages/Fruit.md` in a copy of `tests/fixtures/lsp-rename-garden/before`, renames the page to `fruitcake` from that document, applies the edit and closes the document
- **THEN** the server sends one `window/showDocument` with the URI of `pages/Fruitcake.md` and `takeFocus` true

#### Scenario: A rename that shows no page

- **WHEN** a client merges `Fruit` into `Fruitcake` from a link in `pages/Recipes.md`, or renames the page of `pages/Fruit.md` to `Produce Aisle` from that document, or merges from that document without `window.showDocument.support`
- **THEN** the server sends no `window/showDocument`

### Requirement: Show the merged page once the renamed page's file is gone

The server SHALL send the `window/showDocument` of a merge once, when the renamed page's file no longer exists and the client closes that page's document or reports the file as deleted, within 60 seconds of the answer to the rename.

#### Scenario: The request waits for the deleted file

- **WHEN** a client renames the page of `pages/Fruit.md` to `fruitcake` from that document, applies the edit, closes the document and then reports `pages/Fruit.md` as deleted
- **THEN** the server sends no `window/showDocument` before the edit is applied, one after the document closes, and none for the report of the deleted file

#### Scenario: The editor closes the document before it deletes the file

- **WHEN** a client renames the page of `pages/Fruit.md` to `Fruitcake` from that document, closes the document, applies the edit and reports `pages/Fruit.md` as deleted
- **THEN** the server sends no `window/showDocument` when the document closes, and one with the URI of `pages/Fruitcake.md` after the report

## MODIFIED Requirements

### Requirement: Neovim merges two pages

`mise run lsp:nvim-check` SHALL rename the page of `pages/multi word.md` in its copy of the fixture garden to `pear tart` with `vim.lsp.buf.rename`, and SHALL fail unless `pages/multi word.md` is gone, the window shows `pages/Pear tart.md` and, after `:wall`, `pages/Pear tart.md` holds the block of `multi word` and `pages/Recipes.md` writes `#[[Pear tart]]`.

#### Scenario: The check merges two pages

- **WHEN** a developer runs `mise run lsp:nvim-check`
- **THEN** the output reports the merge and the page it showed, and the task exits with status 0
