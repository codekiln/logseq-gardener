## 1. Spelling rule

- [x] 1.1 Let `last_spellings` in `crates/logseq-gardener-sdk/src/title_spellings.rs` take the page of each property name from its caller, and pass the garden's property-page settings from `reference_only::find`
- [x] 1.2 Record each document's property keys and the spelling it keeps for each page it refers to in `crates/logseq-gardener-sdk/src/index/mod.rs`, and clear the link-only list when they change
- [x] 1.3 Spell a link-only page and its namespace parents from the first document in Logseq's read order, counting longer names and property keys, in `crates/logseq-gardener-sdk/src/index/written_names.rs`
- [x] 1.4 Test the newest journal, a property key, a property value, one file's two spellings, a reordering edit, a name with an outer space, a namespace parent and `NOW` in `crates/logseq-gardener-sdk/src/index/tests.rs` and `reference_only.rs`
- [x] 1.5 Make the agreement tests between the index and the publisher compare spellings

## 2. Parity task

- [x] 2.1 List pages offered in another spelling in `scripts/parity/lsp_pages.py`, and fail `--check` on them
- [x] 2.2 Run `mise run parity:pages` on a copy of logseq-encode-garden before and after the change, and open an issue labelled `parity` for each kind of difference left
- [x] 2.3 Describe the spelling report on `lsg/Ref/Parity-Tasks`

## 3. Try and record

- [x] 3.1 Offer `author` after `[[auth` in LazyVim with `mise run nvim:try` on a copy of logseq-encode-garden
- [x] 3.2 Add the docs journal entry
