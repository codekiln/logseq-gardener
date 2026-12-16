## ADDED Requirements

### Requirement: Open a page by a name that is not URL-safe

In a garden whose `logseq/config.edn` sets `:lsg/url-safe-page-names true`, `lsg.openPage` with a name that leads to no file and that is not URL-safe SHALL show no document and SHALL answer with the page's `uri`, its `title`, `exists` false, `unsafe` true and `suggestion`, the URL-safe name the server suggests or null. With a second argument `{"keepName": true}`, the server SHALL show and answer for the typed name as for any new page. A name that leads to a file, an alias or a journal, and every name in a garden without the setting, SHALL open as before.

#### Scenario: A new name with a space asks first

- **WHEN** a client runs `lsg.openPage` with `Pear tart` in a copy of the LSP fixture garden that sets `:lsg/url-safe-page-names true`
- **THEN** the answer holds `unsafe` true and `suggestion` `Pear-tart`, the server sends no `window/showDocument`, and the garden holds no `pages/Pear tart.md`

#### Scenario: Keeping the typed name opens it

- **WHEN** the client runs `lsg.openPage` with `Pear tart` and `{"keepName": true}` in that garden
- **THEN** the server shows `pages/Pear tart.md` and writes no file

#### Scenario: An existing page with an unsafe name opens

- **WHEN** the client runs `lsg.openPage` with `multi word` in that garden
- **THEN** the server shows `pages/multi word.md` and the answer holds no `unsafe`

#### Scenario: A garden without the setting opens the name

- **WHEN** a client runs `lsg.openPage` with `Pear tart` in the LSP fixture garden
- **THEN** the server shows `pages/Pear tart.md`

### Requirement: Neovim asks which name to use for a page that is not URL-safe

When `lsg.openPage` answers with `unsafe`, lsg's Neovim plugin SHALL ask with `vim.ui.select` between the suggestion, when there is one, and the typed name, and SHALL run `lsg.openPage` with the choice and `{"keepName": true}`. The new page's buffer SHALL hold `-`, with no file on disk. `mise run lsp:nvim-check` SHALL run `:Lsg page` in a copy of the fixture garden that sets the key, once choosing the suggestion and once the typed name.

#### Scenario: Choosing the suggestion

- **WHEN** the check runs `:Lsg page Pear tart` and picks the first item
- **THEN** the items were `Pear-tart` and `Pear tart`, and the buffer is `pages/Pear-tart.md` holding `-`, with no file on disk

#### Scenario: Keeping the typed name

- **WHEN** the check runs `:Lsg page Plum jam` and picks the last item
- **THEN** the buffer is `pages/Plum jam.md` holding `-`
