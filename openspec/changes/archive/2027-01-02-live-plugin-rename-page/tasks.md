## 1. Server

- [x] 1.1 Take a `page` name in `POST /_lsg/live/rename`, find the page as `host.getPage` does, and send the rename to the Neovim that holds the page's file or else the view's leader
- [x] 1.2 Name the route to go to only when the renamed page is the page the view shows

## 2. Browser

- [x] 2.1 Add `host.renamePage` to the live module through `extend`, showing Logseq's error for an empty name and warning under the plugin's id for a refusal

## 3. Checks

- [x] 3.1 In `tests/lsp_live_view.rs`: a page no buffer holds with a namespace child, the page shown, a page only links name, a merge, and the refusals
- [x] 3.2 In `live:rename-browser-test`: another page while the browser stays, an empty name, and the page shown

## 4. Docs

- [x] 4.1 Document the call on `lsg/Ref/Plugin-Host-API`
- [x] 4.2 Add the journal entry file and the pull request's Changelog bullet
