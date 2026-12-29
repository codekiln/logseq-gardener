## 1. SDK

- [x] 1.1 Add `GraphIndex::page_links`, answering each page of a page graph with `to`, `from`, `tag` and `journal`, with tests
- [x] 1.2 Keep the page graph's reference index and graph in `PageGraphIndex`, with its own changed documents, and add `GardenIndex::page_graph`, with tests for each page case in the language-server spec

## 2. Language server

- [x] 2.1 Add the `lsg.pageGraph` command and a test that runs it

## 3. Neovim plugin

- [x] 3.1 Add `:Lsg graph` and `:Lsg graph journals`, the `graph` and `graph_journals` keys on `\g` and `\G`, and their help in `doc/lsg.txt`
- [x] 3.2 Add a plugin test that picks a page from `:Lsg graph`

## 4. Docs

- [x] 4.1 Update the Page graph row and the Gaps table on the Right Sidebar audit page
- [x] 4.2 Add `\g` and `\G` to the lesson that covers links and to the Neovim cheat sheet
- [x] 4.3 Add today's journal entry
- [x] 4.4 Try it with `mise run nvim:try --garden` on logseq-encode-garden
