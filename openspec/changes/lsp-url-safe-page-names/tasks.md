## 1. SDK

- [x] 1.1 Read `:lsg/url-safe-page-names` into `GardenSettings`, with tests
- [x] 1.2 Decide whether a page name is URL-safe, say what makes it unsafe, and suggest a name, with tests
- [x] 1.3 List the `url-unsafe-page-name` problem on the page's `title::` value or first line, with tests

## 2. Server

- [x] 2.1 Publish the warning for open documents only
- [x] 2.2 Offer the quick fix through the rename's plan and edit, disabled or left out when the rename is refused
- [x] 2.3 Add end-to-end tests in `tests/lsp_url_safe_page_names.rs`: the setting on and off, a space, a `%` escape, the rename, a merge, an alias, no suggestion, and a garden in a folder of a repository

## 3. Docs and checks

- [x] 3.1 Show the key, the warning and `<leader>ca` in `lsg/How To/Edit a Garden in Neovim`, and mention the key in the `lsg lsp` help text if it lists settings
- [x] 3.2 Add the day's entry to the docs journal
- [x] 3.3 Check the warning and the quick fix in headless Neovim on a copy of a garden, and run `mise run ci`
