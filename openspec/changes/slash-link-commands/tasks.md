## 1. Language server

- [x] 1.1 Add `Link` and `Image link` to the `/` commands after `Block embed`, writing `[]()` and `![]()` with the cursor at the URL and a second stop at the label
- [x] 1.2 Write a candidate with a second stop as the snippet `[$2]($1)$0`, and keep plain text with the cursor at the URL
- [x] 1.3 Test the order, the stops and the snippet in the SDK unit tests and `tests/lsp_completion.rs`

## 2. Documentation

- [ ] 2.1 Update the "Write a link" row and remove its gap on the External Links audit page
- [ ] 2.2 Add the link commands to the editing How To and the Neovim Cheat Sheet
- [ ] 2.3 Add today's docs journal entry

## 3. Try it

- [ ] 3.1 Try `/link` and `/image` with `mise run nvim:try --garden` on a copy of a garden
