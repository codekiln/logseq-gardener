## ADDED Requirements

### Requirement: Search the text of every block

`lsg lsp` SHALL answer `workspace/executeCommand` for `lsg.searchBlocks`, whose argument is an object with `query`, the typed text, and an optional `textDocument`, the page the search starts from. It SHALL answer with the blocks of every page and journal with a file whose text holds every word of the query, matched as the `((` menu matches a block: on any line of the block, without the dash and the properties Logseq hides, punctuation left out. Logseq 0.10.15's search box finds blocks this way and asks for at most 100 ([`cmdk.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs#L275-L311)), so the answer SHALL hold at most 100 blocks, best match first, with the blocks of the `textDocument`'s page before the rest, as Logseq's "Current page" group comes before "Blocks". Each block SHALL carry `uri`, the `range` of its first line, `page`, the title of its page, `parents`, the first line of each block above it with the outermost first, `text`, its lines without the properties Logseq hides, and `currentPage`. A query with no word, such as `#` alone, SHALL find nothing, and an argument without `query` SHALL be an error. The command SHALL read an open buffer's text in place of its file.

A block lives in a file, so only a page or journal with a file can hold one: a page that only links, tags, property values, aliases or a namespace name, and a journal without a file, hold no block and have no results. A page hidden by `:hidden` is not in the index and has no results. `public:: false` hides a page only from publishing, so its blocks are found, as in Logseq's app. The pages Logseq makes for property keys and in every graph, such as `TODO` and `Contents`, hold blocks only when they have a file, and then they are searched like any page. The letter case of a page's name does not apply, since the search matches block text, not page names.

#### Scenario: A word on a block's later line

- **WHEN** `pages/Roof.md` holds `- Plans` with a child block whose lines are `Meeting notes` and `We chose the zinc roof.`, and the client runs `lsg.searchBlocks` with `{ "query": "chose zinc" }`
- **THEN** the answer holds that block with `page` `Roof`, `parents` `["Plans"]` and `text` `Meeting notes\nWe chose the zinc roof.`

#### Scenario: The current page comes first

- **WHEN** `pages/Shed.md` and `pages/Roof.md` both hold a block with `zinc`, and the client runs `lsg.searchBlocks` with `query` `zinc` and the `textDocument` of `pages/Shed.md`
- **THEN** the first block is on `Shed`, with `currentPage` true, and the next has `currentPage` false

#### Scenario: Hidden properties don't match

- **WHEN** a block writes `id:: 66f1a2b0-…` and the query is `66f1a2b0`
- **THEN** the answer is empty
