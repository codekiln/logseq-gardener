## 1. Site

- [x] 1.1 Turn `PreviewSite::render_empty_journal` into `render_empty_page`, which draws any title with one empty block, and a journal page for a journal title

## 2. Server

- [x] 2.1 Answer `GET /_lsg/live/address` for a name no page has with the file a link to it opens, unless a file is already there
- [x] 2.2 Keep each empty page's title and file in the site thread, and reach the page from its file for buffers, cursors, zooms and following
- [x] 2.3 Draw the empty block from an empty buffer of the page's file, with its line and version, and wait for the save once the buffer holds text
- [x] 2.4 Answer `host.createPage` without properties with the empty page's address

## 3. Checks

- [x] 3.1 In `tests/lsp_live_view.rs`: the address of a name no page has for each parity case, `createPage` without properties, and typing into the empty page until the save
- [x] 3.2 In `live:open-page-browser-test`: a name no page has opens an empty page, and typing in its block writes Neovim's buffer

## 4. Docs

- [x] 4.1 Update `lsg/Ref/Plugin-Host-API` and the audit's rows that name the empty page
- [x] 4.2 Add the journal entry file and the pull request's Changelog bullet
