## 1. One root per garden

- [x] 1.1 Add `server.lsp_root(source)`, the garden root with symbolic links resolved, and use it in the `root_dir` function
- [x] 1.2 Resolve the root in the garden start screen's `client(root)` the same way, so it finds the running client
- [x] 1.3 Add `server.duplicates()`, the running clients grouped by the real path of their root, keeping groups of two or more

## 2. Report and check

- [x] 2.1 Warn in `:checkhealth lsg` for each garden with two clients, naming the folder and the ids, with a command that stops the newer one by its id (`:lsp stop` takes a name, so it would stop both)
- [x] 2.2 Add `tests/nvim/one_client.lua` to `mise run lsp:nvim-check`: a page, a page through a link, the start screen's client through a link, `:lsp restart` and a `logseq/config.edn` change each leave one client and one `lsg lsp` process, and two clients forced for one garden make the health check warn
- [x] 2.3 Confirm the check fails without 1.2, then passes with it

## 3. Record

- [ ] 3.1 Comment on Issue #1937 with what was tried and the explanation the evidence supports
- [ ] 3.2 Add the docs journal entry and the pull request's changelog
