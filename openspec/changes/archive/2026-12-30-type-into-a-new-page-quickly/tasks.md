## 1. Update names without rebuilding them

- [x] 1.1 Add `PageNameIndex::remove`, `candidates_where` and `link_where`, and update the name index and the namespace index for one document in `GardenIndex::replace`, rebuilding both only when a file outside the note folders is involved
- [x] 1.2 Leave open buffers out of completion's cached page names, add their titles, aliases, namespace parents and written names on each request, and keep the cached list when an open buffer's title changes
- [x] 1.3 Test the index against a fresh load with a file outside the note folders, and test that new pages in buffers are offered as saved files are, without building the list again

## 2. Guard the first keystrokes

- [x] 2.1 Make `mise run lsp:typing` type into a new, empty page from its first character and fail when a keystroke there takes over 50 ms
- [x] 2.2 Measure on logseq-encode-garden before and after, and record the numbers on Issue #1213 and in the journal
