## Context

Logseq 0.10.15 keeps one spelling, `:block/original-name`, for each page. For a page that no file holds, the spelling comes from the references its parser reads:

- It reads the journals first, newest first, then the other files by path. `crate::block_ids::read_order` already models this order for the publisher.
- When a later file refers to a page that already exists, `page-name->map` keeps the existing spelling ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L287-L332)). So the first file read decides.
- It lower-cases a property key before it makes the key's page: `extract-properties` turns `Author::` into `:author` ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L204-L238)), and `get-page-refs-from-property-names` makes the page `author` from it ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L134-L149)).
- Within one file, the last block that names the page gives the spelling. Within one block, the property names win over the names in its text. The requirement "Spell a page without a file as the last block that names it does" in `garden-graph` already states this, and `crate::title_spellings::last_spellings` implements it.

Before this change, `lsg` had two rules for this spelling. The publisher's `reference_only::find` followed Logseq's read order, but when one file wrote several spellings it ignored the property names. The language server's index took the first file by path, where `journals/2025_01_01.md` sorts before `journals/2026_01_01.md`, and that file's first spelling. It left property keys to a separate list that lost to any link.

Measured with `mise run parity:pages` on a copy of logseq-encode-garden at `a5340a7eb`, against Logseq 0.10.15's export of it, on 2026-12-28: completion offered 18 pages in another letter case from Logseq's title before this change, and 13 after it. Of the 13, 6 are titles and aliases of pages with a file, tracked in [Issue #1675](https://github.com/codekiln/logseq-gardener/issues/1675), and 7 are namespace parents, tracked in [Issue #1676](https://github.com/codekiln/logseq-gardener/issues/1676).

## Goals / Non-Goals

**Goals:**

- The language server and the publisher give a page that no file holds the spelling Logseq keeps, by one rule.
- `parity:pages` shows every page completion offers in another spelling, so the next difference is found by the task and not by hand.

**Non-Goals:**

- Spell titles and aliases of pages with a file as Logseq does in the language server ([Issue #1675](https://github.com/codekiln/logseq-gardener/issues/1675)).
- Spell namespace parents as Logseq does ([Issue #1676](https://github.com/codekiln/logseq-gardener/issues/1676)).

## Decisions

### The index chooses the spelling from the first writer in Logseq's read order

The index keeps, for each page name, the documents that write it. It now also keeps the documents that write each property key, in the form Logseq stores the key. To spell a name, it takes the first of those documents in Logseq's read order. When that document writes a single spelling, that spelling wins: the property key's lower-case name or the one spelling its links write. Otherwise the index asks `last_spellings` for the spelling Logseq's parser keeps in that document.

Calling `reference_only::find` from the index would share more code, but it reads every document's names on each change to the set of names, and completion asks for this list as a person types. The index already keeps the writers of each name up to date, so choosing among them costs a sort of a few paths per name. The agreement test between the index and the publisher now compares spellings as well as names, so the two stay in step.

### A document records the names it writes in several spellings

`last_spellings` parses the document's blocks again, which costs far more than reading the index's maps. The index records, for each document, the names it writes in more than one spelling. Only for those names, and only in the first writer, does it call `last_spellings`.

### `last_spellings` takes the page of each property name from its caller

Which property keys make a page depends on the garden's `:property-pages/enabled?` and `:property-pages/excludelist`. The function used to take a flag and decide itself. It now takes a function that gives the page for a property name, or none, so the publisher and the index each pass the garden's settings.

### `parity:pages` reports spelling and fails `--check` on it

Logseq's `[[` menu shows the spelling it keeps, so a different spelling is a parity difference a reader sees. The task lists each such page with Logseq's spelling and `lsg`'s, and `--check` fails on them as on a missed page. The task runs outside `mise run ci`, so this fails no pull request.

## Risks / Trade-offs

- [A garden whose property keys and links name the same page in many files] → The index sorts that page's writers on each rebuild of the list. The writers of one name are few in the gardens measured, and the list stays cached until a name changes.
- [The two remaining kinds of difference] → Each has an issue with the pages measured, so the work is visible and `parity:pages` shows when it is done.
