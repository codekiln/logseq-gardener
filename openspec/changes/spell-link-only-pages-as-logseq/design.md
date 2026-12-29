## Context

Logseq 0.10.15 keeps one spelling, `:block/original-name`, for each page. For a page that no file holds, the spelling comes from the references its parser reads:

- It reads the journals first, newest first, then the other files by path. `crate::block_ids::read_order` already models this order for the publisher.
- When a later file refers to a page that already exists, `page-name->map` keeps the existing spelling ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L287-L332)). So the first file read decides.
- It lower-cases a property key before it makes the key's page: `extract-properties` turns `Author::` into `:author` ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L204-L238)), and `get-page-refs-from-property-names` makes the page `author` from it ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L134-L149)).
- Within one file, the last block that names the page gives the spelling. Within one block, the property names win over the names in its text. The requirement "Spell a page without a file as the last block that names it does" in `garden-graph` already states this, and `crate::title_spellings::last_spellings` implements it.

Before this change, `lsg` had two rules for this spelling. The publisher's `reference_only::find` followed Logseq's read order, but when one file wrote several spellings it ignored the property names. The language server's index took the first file by path, where `journals/2025_01_01.md` sorts before `journals/2026_01_01.md`, and that file's first spelling. It left property keys to a separate list that lost to any link.

Measured with `mise run parity:pages` on a copy of logseq-encode-garden at `a5340a7eb`, against Logseq 0.10.15's export of it, on 2026-12-28: completion offered 18 pages in another letter case from Logseq's title before this change, and 13 after it. The rest are of two other kinds. Six are titles and aliases of pages with a file, tracked in [Issue #1675 · Completion spells a page's title or alias differently from Logseq when files write it in several cases](https://github.com/codekiln/logseq-gardener/issues/1675). Seven are namespace parents, most of them parents of pages with a file, which completion lists from the titles before the names links write, tracked in [Issue #1676 · A namespace parent with no file takes a different spelling from Logseq's](https://github.com/codekiln/logseq-gardener/issues/1676). On the same garden, the language server and the publisher now give every page that no file holds the same spelling.

## Goals / Non-Goals

**Goals:**

- The language server and the publisher give a page that no file holds the spelling Logseq keeps, by one rule.
- `parity:pages` shows every page completion offers in another spelling, so the next difference is found by the task and not by hand.

**Non-Goals:**

- Spell titles and aliases of pages with a file as Logseq does in the language server ([Issue #1675 · Completion spells a page's title or alias differently from Logseq when files write it in several cases](https://github.com/codekiln/logseq-gardener/issues/1675)).
- Spell the namespace parents that completion takes from the titles of pages with a file as Logseq does ([Issue #1676 · A namespace parent with no file takes a different spelling from Logseq's](https://github.com/codekiln/logseq-gardener/issues/1676)).

## Decisions

### Each document records the spelling Logseq keeps for every page it refers to

When the index reads a document, it records the spelling the document gives each page it refers to: each name it writes, each namespace parent of one, and the page of each property key it writes. Where the document gives a page more than one spelling, the index asks `last_spellings` once for all of them, so each document is parsed again at most once, when it changes. An edit that changes any recorded spelling, even one that only reorders blocks, clears the list of link-only pages.

Calling `reference_only::find` from the index would share more code, but it reads every document's names whenever the list is rebuilt, and completion asks for the list as a person types. On logseq-encode-garden, loading the index takes as long as before the change.

### The first document in Logseq's read order spells the page

The index keeps the documents that write each page name, and now also those that write each property key. To spell a page, it takes the earliest, in Logseq's read order, of the documents that write the name, a longer name under it, or a property key whose page it is, and returns that document's recorded spelling. A page Logseq creates in every graph keeps Logseq's spelling, and a name with a space at either end gets none. The agreement tests between the index and the publisher compare spellings as well as names, so the two stay in step.

### `last_spellings` takes the page of each property name from its caller

Which property keys make a page depends on the garden's `:property-pages/enabled?` and `:property-pages/excludelist`. The function used to take a flag and decide itself. It now takes a function that gives the page for a property name, or none, so the publisher and the index each pass the garden's settings. Within a block the property key's page now wins even when the text writes the same name.

### `parity:pages` reports spelling and fails `--check` on it

Logseq's `[[` menu shows the spelling it keeps, so a different spelling is a parity difference a reader sees. The task lists each such page with Logseq's spelling and `lsg`'s, and `--check` fails on them as on a missed page. The task runs outside `mise run ci`, so this fails no pull request.

## Risks / Trade-offs

- [A large namespace whose parent no file holds] → To spell the parent, the index looks at the writers of every name under it. The list of link-only pages is rebuilt only when a recorded spelling or title changes, or when the set of open buffers changes.
- [The first document to spell a page is open in the editor] → The cached list leaves out what open buffers write, so it takes the spelling from the next document, and completion keeps that spelling for the name. The difference lasts while that document is open.
- [The two remaining kinds of difference] → Each has an issue with the pages measured, so the work is visible and `parity:pages` shows when it is done.
