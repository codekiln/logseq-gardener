## Context

`GardenIndex::page_names` in `crates/logseq-gardener-sdk/src/index/completion.rs` built page candidates from documents only: titles, aliases and the namespace parents of titles. `GardenIndex::namespace_tree` listed link-only children for the `{{namespace}}` hover from its own loop over `page_links` ([PR #901](https://github.com/codekiln/logseq-gardener/pull/901)). The publisher finds reference-only pages in `crate::reference_only::find` from the published documents. The `reference-only-pages` spec says its purpose is that "the CLI, the language server and the publisher agree on which pages exist", but nothing tested that.

[Issue #1004](https://github.com/codekiln/logseq-gardener/issues/1004) proposal B asks for one known-pages set shared by completion, hover, diagnostics and the publisher, and a requirement that they agree. The journal replay of [PR #1008](https://github.com/codekiln/logseq-gardener/pull/1008) on the encode garden, latest 30 journals, missed all 32 link-only names in completion before this change and none after it.

## Goals / Non-Goals

**Goals:**

- Offer every page Logseq has in `[[`, `#` and `tags::` completion, including pages only links, tags and page-valued property values create.
- Draw completion and the `{{namespace}}` hover from one set of written page names, and test that set against the publisher's reference-only pages.

**Non-Goals:**

- Move the publisher onto the index's set. The publisher reads published documents only, so a page only a withheld file links stays unresolved there; the index reads every file. The agreement test covers a garden that publishes every file.
- List link-only pages in the published Hierarchy section, a candidate on the loop page that needs a route for a generated page.
- Make the publisher and the language server read the few names their parsers still disagree on ([Issue #1009](https://github.com/codekiln/logseq-gardener/issues/1009)).

## Decisions

- **One set in the index.** `GardenIndex::written_page_names` returns each name `page_links` holds and each namespace parent of one, by lookup key, in the spelling of the first document that writes it; a space before a slash stays in the parent's name, as `reference-only-pages` requires. `GardenIndex::link_only_pages` keeps the names no file answers to, and gives a name that spells a date the garden's journal title. `namespace_tree` and `page_names` both read from these.
- **A kind of its own.** Candidates get `CandidateKind::Linked`. The server shows them with the item kind File, as Logseq shows them as pages, and the detail `linked, no file yet`, which tells a person that following the link creates the file.
- **Names come after titles, aliases and namespace parents.** A name a file already answers to keeps its existing candidate, so a link-only spelling never hides a title's.
- **The name being typed is not a page.** Typing `#fru` writes the tag `fru` into the buffer. A name, or a namespace parent of it, that only the occurrence at the cursor writes is left out, so the menu does not offer what the person is in the middle of typing.
- **Spellings are kept per document, and the list is cached.** Building the set read every first writer's occurrences and cost about 200 ms per request on the encode garden. Each `IndexedDocument` now keeps its first spelling of every name it writes, and the index keeps the link-only list until an edit changes a document's title, aliases or written names. Measured on the encode garden at `b29463556` with a release build: completion took a median 24 ms (17 ms before), and 75 ms when each key of a tag changes the buffer's written names.
- **Agreement is a test.** A unit test compares `link_only_pages` with `reference_only::find` over every document of `tests/fixtures/lsp-garden`. An ignored test does the same for the garden in `LSG_AGREEMENT_GARDEN`; on the encode garden the language server's set is a subset of the publisher's, which also holds four names from Markdown links to files and a page file name its parser reads differently (Issue #1009).

## Risks / Trade-offs

- Typing a tag clears the cache at each key, so those requests cost about 50 ms more. The 100 ms target still holds on the largest garden measured.
- The first document by path spells a link-only name, while the publisher takes the first file in Logseq's parse order. A name spelled differently in different files can show another letter case in the menu than on the published page.
