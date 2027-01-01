## ADDED Requirements

### Requirement: Draw a new page that new text names

`PreviewSite::render_new_page` SHALL take a source path, its new text, other pages' unsaved text and a route, and, when `render_text` with that text gives a new page that route, SHALL answer the new page's title and the bytes a fresh preparation of the garden with the new text serves at that route, reading other pages as `render_text_with` reads them, as Logseq 0.10.15 opens a page as soon as a block names it ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)). The page SHALL show the tagged pages, linked references and unlinked mentions that preparation shows, and the files it loads, such as its reference fragments, SHALL become available from `get`. The prepared site SHALL keep serving every other route as prepared.

The page's Hierarchy section SHALL list the new pages of the text as a fresh preparation lists them, such as `Cherry/Pit` on `Cherry` when the text names both.

`render_new_page` SHALL answer nothing when `render_text` answers `PrepareAgain` for the text, when the text gives no new page that route, or when the new text holds a query or a `{{cards}}` deck, whose blocks the new page's references would show with the old text's results.

The page cases Logseq parity lists come out as follows:

- a page with a file, an alias, a journal with a file and a namespace parent with a file are pages the prepared site serves, so this requirement does not apply;
- a page that only a link names, a page that only a tag names and a page that only a property value names draw as new pages, the tag's page listing the edited page among its tagged pages;
- a namespace name whose parent has no file draws the name's page and each new parent's page;
- a journal date with no file draws as a new journal page, with no hierarchy section, as preparation draws it;
- a name in another letter case than an existing page's title resolves to that page, so this requirement does not apply;
- a page hidden by `public:: false` or by `:hidden` follows `Draw a link to a new page`: a name that waits there answers nothing here;
- a new property key's page and the pages Logseq creates in every graph, such as `TODO`, follow the rule for a page that only links name.

#### Scenario: A new link's page

- **WHEN** the new text of `pages/Apple.md` adds `- plant a [[Cherry]] tree`, no page answers to `Cherry`, and `pages/Banana.md` mentions `cherry` in plain text
- **THEN** `render_new_page` answers `Cherry` and the page at the route `render_text` gave it, with the block of `pages/Apple.md` in its linked references and `pages/Banana.md` in its unlinked mentions, matching the fresh preparation byte for byte

#### Scenario: A new namespace name

- **WHEN** the new text adds `[[Stone/Cherry]]`, and no page answers to `Stone` or `Stone/Cherry`
- **THEN** `render_new_page` answers both pages at their routes, each with its Hierarchy section, matching the fresh preparation

#### Scenario: A new journal date

- **WHEN** the new text adds `[[Jan 2nd, 2027]]`, and no journal file has that date
- **THEN** `render_new_page` answers the journal page at its route, matching the fresh preparation

#### Scenario: A route the text doesn't give

- **WHEN** the route is not one `render_text` gave a new page of the text, or the text waits for a save
- **THEN** `render_new_page` answers nothing
