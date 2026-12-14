## Why

In Logseq a page exists as soon as a block links it, tags it or lists it in a page-valued property, and `[[` offers it like any other page; picking it from the menu is how a person writes the next link to it. `lsg lsp` offered only pages with a file, so on codekiln's first journaling session in Neovim a page the journal already linked was missing ([Issue #1003](https://github.com/codekiln/logseq-gardener/issues/1003)). The SDK decided "which pages exist" in three places that never had to agree. The journal replay of [Issue #1004](https://github.com/codekiln/logseq-gardener/issues/1004) found every link-only name missing from completion on codekiln's garden. One set of written page names, shared by completion and the `{{namespace}}` hover and tested against the publisher's reference-only pages, removes that class of gap rather than this one case.

## What Changes

- The SDK gains one set of the page names a garden writes in links, tags and page-valued property values, with their namespace parents, and the link-only pages among them.
- `[[`, `#` and page-valued property completion offer link-only pages, titled as the first document that writes them spells them, and a date's name as the journal title. The item says `linked, no file yet`. A name only the text at the cursor writes, such as a tag being typed, is left out.
- The `{{namespace}}` hover lists its link-only children from the same set.
- A test checks that the language server's link-only pages are the publisher's reference-only pages on the fixture garden, and an ignored test checks the same on any garden.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: page name candidates include link-only pages.
- `language-server`: completion marks a page without a file.
- `reference-only-pages`: the language server and the publisher agree on which pages only references create.

## Impact

- New `crates/logseq-gardener-sdk/src/index/written_names.rs`; `completion.rs` and `namespace_macros.rs` use it. `IndexedDocument` keeps each document's first spelling of every page name it writes, and the index caches the link-only pages until a title, alias or written name changes.
- `crates/logseq-gardener-lsp/src/features/completion.rs`: the item kind and detail.
- Completion on codekiln's garden takes about 24 ms instead of 17 ms, and about 75 ms while typing a tag, under the 100 ms target.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [`page-name->map` in Logseq 0.10.15's graph parser](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L295-L318)
