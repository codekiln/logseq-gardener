## 1. Engine

- [x] 1.1 Add `:block/scheduled`, `:block/deadline`, `:block/tags` and `:block/namespace` to the subset, with the kind of entity and the value of each
- [x] 1.2 Add the source methods, `PageLinks` and `linked_page_names`, and read `_` as an entity
- [x] 1.3 Add the dates to a pulled block
- [x] 1.4 Unit tests for the guide's deadline and tag examples, `page-tags`, `all-page-tags`, `namespace` and a namespace parent

## 2. Sources

- [x] 2.1 Read planning dates per block in the garden source, and add the pages tags and namespaces name
- [x] 2.2 Link the publisher's pages by tag and namespace
- [x] 2.3 Share one reading of a `tags::` value with the simple query evaluator
- [x] 2.4 Move the "can't run" examples in tests from `:block/scheduled` to `:block/parent`, and add the index scenario

## 3. Docs and try

- [ ] 3.1 Update the Queries audit rows and gap table, the compatibility page and the `\jn` key page
- [ ] 3.2 Add today's journal entry
- [ ] 3.3 Try `gr` and `\jn` with `mise run nvim:try` on logseq-encode-garden
