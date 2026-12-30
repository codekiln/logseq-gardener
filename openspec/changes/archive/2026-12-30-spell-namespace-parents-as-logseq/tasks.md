## 1. Language server

- [x] 1.1 Record the documents whose titles sit under each namespace parent, and take them as references in `link_spelling`
- [x] 1.2 Add each title parent to the document's kept spellings, after the names its blocks write
- [x] 1.3 Spell completion's namespace parents, the `{{namespace}}` hover rows and the namespace picker with that spelling
- [x] 1.4 Let an open buffer respell a cached namespace parent
- [x] 1.5 Give advanced queries the kept spelling as the original name of a page without a file
- [x] 1.6 Test each case of the `garden-index` and `language-server` and `garden-advanced-queries` scenarios

## 2. Publisher

- [x] 2.1 Add `reference_only::parent_spellings` and title generated namespace pages with it
- [x] 2.2 Give the Hierarchy section's prefix rows the generated pages' titles
- [x] 2.3 Update the tests that asserted the smallest spelling

## 3. Check

- [x] 3.1 Run `mise run parity:pages` on a copy of logseq-encode-garden before and after, and record the differences in the pull request
- [x] 3.2 Open a `parity` issue for the app's 100-file batches
