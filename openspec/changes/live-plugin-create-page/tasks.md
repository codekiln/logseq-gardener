## 1. Server

- [x] 1.1 In `pages.rs`, turn a call's properties into Logseq's property lines and build the new page's text and its `getPage` answer
- [x] 1.2 Add `POST /_lsg/live/create-page` in `http.rs` and `ToMain::CreatePage` in `mod.rs`: find, refuse, write with `create_new`, read the file into the index, and open it in the leading Neovim with `redirect`
- [x] 1.3 Add `ToSite::Created` in `site.rs`, answered after the next preparation when a file change is waiting

## 2. Browser

- [x] 2.1 Add `host.createPage` to the live module through `extend`, leaving the shared host module within its size budget
- [x] 2.2 Go to the new page's route from `live.js`, marked as the page the view is leaving for

## 3. Checks

- [x] 3.1 In `tests/lsp_live_view.rs`: an existing page by another case and by alias, a page only a link names, a cleaned name that finds a page with a file, a page with properties and the file Logseq writes in the plugin's order, a page without properties that writes nothing, an existing file or open buffer refused, a non-Markdown format refused, and `redirect` opening the file in Neovim
- [x] 3.2 In `live:plugin-browser-test`, a plugin makes a page and the browser goes to it

## 4. Docs

- [x] 4.1 Document the call on `lsg/Ref/Plugin-Host-API`
- [x] 4.2 Add the journal entry file and the pull request's Changelog bullet
