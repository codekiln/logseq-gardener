## ADDED Requirements

### Requirement: Answer a page's linked references as lines to edit

The `lsg.linkedReferences` command SHALL take the URI of a page's file and answer with the page's `title`, the `count` of blocks that name the page, and its `blocks`. These are the blocks Logseq 0.10.15 lists in the page's linked references: each block of another file that names the page by its title or an alias, as a link, a tag or a page name in a property value, grouped by page with journals newest first and the blocks at the top of their page first ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L189-L245)). The page's own blocks SHALL be left out. Each block SHALL give its file's `uri`, its page's title as `page`, the first line of each of its nearest three parent blocks as `breadcrumb`, after `…` when older ones come before them, its first line counted from 0 as `start`, and its `lines` and all its children's lines as its file holds them. A name before a page's first bullet SHALL give the page's properties as the block. A block that sits inside another block of the answer SHALL show only inside that one, and SHALL still count.

The page cases of the Logseq parity rule:

- A page with a file, an alias, a name written in another letter case, and names from tags and property values all follow the page references `gr` already finds, and the scenarios below cover them.
- A journal with a file follows the same rule. A journal with no file SHALL answer with the blocks that name its date, as Logseq lists them for a journal that only links name.
- A page that only links, tags or a property value name, and a namespace parent with no file, have no file to open in an editor, so no editor asks for them; a URI that is not a journal's and has no file SHALL answer with no blocks.
- `public:: false` hides a page only from publishing, so its linked references still show, as in the Logseq app. A file under `:hidden` in `logseq/config.edn` is not part of the graph, so it gives no linked references and has none.
- The pages Logseq makes for property keys and creates in every graph, such as `TODO`, have no file unless the person writes one, and then follow the first case.

#### Scenario: A block with its children under its parent

- **WHEN** `pages/Orchard.md` holds `- Trees` with a child `- Plant [[Apple]]` that has children, and the editor asks for `pages/Apple.md`
- **THEN** the answer's block has `page` `Orchard`, `breadcrumb` `["Trees"]`, the child's line as `start`, and the child's lines with all its children's, collapsed ones included

#### Scenario: Journals first, an alias, a tag and a property value

- **WHEN** `pages/Apple.md` writes `alias:: Malus`, two journals name `[[apple]]` and `#Apple`, a page block names `[[Malus]]` and a page writes `tags:: Apple`
- **THEN** the journals come first, newest first, then the page block, then the page's `tags::` line as its block

#### Scenario: A nested reference shows once

- **WHEN** a block names `[[Malus]]` and its child names `[[Apple]]`
- **THEN** the answer has one block with both lines, and `count` counts both blocks

#### Scenario: A journal with no file

- **WHEN** a page names `[[Dec 24th, 2026]]` and no file holds that journal, and the editor asks for `journals/2026_12_24.md`
- **THEN** the answer's title is `Dec 24th, 2026` and its block is that page's block

#### Scenario: A URI outside the garden

- **WHEN** the editor asks for a file outside the garden
- **THEN** the answer has an empty title, a count of 0 and no blocks
