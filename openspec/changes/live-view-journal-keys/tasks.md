## 1. Server

- [x] 1.1 Split `lsg.openJournal` so the view can open a given date's journal in the leading Neovim
- [x] 1.2 Add `POST /_lsg/live/journal`: check the token, resolve the shown route, work out the day, open it in Neovim while following, and answer the route
- [x] 1.3 Serve a journal with no file and no page as an empty journal page at its title's route, and carry whether journals are on in the page's settings

## 2. Browser

- [x] 2.1 Bind `g n`, `g p` and `g t` in `live.js`, outside text fields, when journals are on
- [x] 2.2 List the keys in the palette, the Help card and the site search's commands beside `g j`

## 3. Checks

- [x] 3.1 Tests in `tests/lsp_live_view.rs` for each key, a journal with no file, a page that is no journal, following off, journals off, and the token
- [x] 3.2 Browser check of the keys and the palette, and a try with `mise run nvim:try` on a copy of a real garden

## 4. Docs

- [x] 4.1 Update the audit's journals page and the live view's How-To, write a journal entry file and the pull request's `## Changelog`
