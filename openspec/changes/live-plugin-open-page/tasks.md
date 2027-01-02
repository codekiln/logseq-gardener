## 1. Server

- [x] 1.1 Add `GET /_lsg/live/address`, which finds a page by `name` as `host.getPage` does, or a block by `uuid`, and answers with the page's address from the site thread
- [x] 1.2 Give the address of a journal title with no file or link as an empty journal page

## 2. Browser

- [x] 2.1 Let `lsg-sidebar.js` take page and block cards from a script, and have the shell pass them on
- [x] 2.2 Add `view.open` to `live.js`, which goes to an address as a link click does, with `replace` and a fragment
- [x] 2.3 Add `host.openPage`, `host.pushState`, `host.replaceState` and `host.openInSidebar` through `extend`, warning under the plugin's id

## 3. Checks

- [x] 3.1 In `tests/lsp_live_view.rs`: the route's answer for each parity case, a block's uuid and the refusals
- [x] 3.2 A browser test: open a page, replace, an anchor, an alias, a name that warns, and the sidebar for a page, a block of another page and a block of the page shown

## 4. Docs

- [x] 4.1 Document the calls on `lsg/Ref/Plugin-Host-API`
- [x] 4.2 Add the journal entry file and the pull request's Changelog bullet
