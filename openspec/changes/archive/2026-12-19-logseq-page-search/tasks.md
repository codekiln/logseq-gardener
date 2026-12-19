## 1. Port Logseq's page search

- [x] 1.1 Port Logseq 0.10.15's normalization, remove-accents 0.4.2's accent table and Fuse.js 6.4.6's Bitap search to the Rust module `page_search`, with Logseq's filtering after Fuse and its `[[` menu order
- [x] 1.2 Port the same search to the browser engine's `page-search.js`, spliced into the published engine
- [x] 1.3 Add `mise run search:page-fixture`, which runs the real Fuse.js and remove-accents over a list of names, and Rust and Node tests that compare both ports with its fixture
- [x] 1.4 Break ties between scores by each name's place in Logseq's index, ClojureScript's hash set order, in both ports and in the fixture generator
- [x] 1.5 Search page names on threads, keep the best 100 in a heap, and skip names whose lower bound cannot beat the 100th

## 2. Use the page search everywhere

- [x] 2.1 Build completion's page name candidates from the page search in Logseq's `[[` menu order, with no names for blank typed text and without the page being edited
- [x] 2.2 Keep the list of page names between requests, leave out the names only open buffers write and search those on each request, and clear the list as the design describes
- [x] 2.3 Build the list when a buffer opens or closes
- [x] 2.4 Answer `lsg search` and the published site's page search from the page search, with an alias as its own row, and regenerate the search fixture

## 3. Keep the editor's menu in the server's order

- [x] 3.1 Send the typed text as every completion item's `filterText` and mark every completion list incomplete
- [x] 3.2 Add the LazyVim and blink.cmp order check to `mise run nvim:lazyvim-check`, and confirm it fails on main
- [x] 3.3 Compare lsg's `[[` candidates with Logseq 0.10.15's menu read by `mise run parity:menu` on logseq-encode-garden

## 4. Set the time budget

- [x] 4.1 Add `mise run lsp:typing`, which times each keystroke's completion request and fails over budget
- [x] 4.2 Run it in CI's `lsp-replay` job on the pinned encode garden commit
- [x] 4.3 Record the measurements and the budget in the design

## 5. Finish

- [x] 5.1 Add third-party notices for the Fuse.js port and the remove-accents table
- [x] 5.2 File issues for the property value menu ([Issue #1212 · Completion after tags:: offers every page name where Logseq offers the tags already written](https://github.com/codekiln/logseq-gardener/issues/1212)), for the first keystroke in a new page ([Issue #1213 · The first keystroke in a new page and the first `[[` completion after it are slow on a large garden](https://github.com/codekiln/logseq-gardener/issues/1213)) and for the spelling of a name written in several letter cases ([Issue #1214 · lsg keeps a different spelling than Logseq for a name written in several letter cases](https://github.com/codekiln/logseq-gardener/issues/1214))
- [x] 5.3 Add the docs journal entry
- [x] 5.4 Run `mise run ci`
