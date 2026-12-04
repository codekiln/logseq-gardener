## ADDED Requirements

### Requirement: The places in one document that name a subject

`GardenIndex::highlights` SHALL return, in source order, the ranges of the document at a path that `references` with the declaration would list for what the offset names: the page, block or property key of the occurrence there, or the journal of a planning date there. The start of a page's file SHALL be left out. A name in the page's own `alias::` property and the `id::` value of the block Logseq gives the id SHALL be marked as declarations. In plain text, in a planning date's keyword, and for a path the index does not hold, the list SHALL be empty.

#### Scenario: Pages, blocks, keys and a journal

- **WHEN** `pages/Notes.md` writes `alias:: [[Notebook]]`, `[[Fruit/Apple]]`, `[[malus]]` for an alias of `Fruit/Apple`, `#[[fruit/apple]]`, a block reference and a block embed of a block in another file, `[[Notebook]]`, two `type::` lines, `SCHEDULED: <2026-01-02 Fri>` and `[[Jan 2nd, 2026]]`, and a caller asks at each
- **THEN** the three names of `Fruit/Apple` are listed together; at the `[[Notebook]]` in the text the one in `alias::` comes first as a declaration; the reference and the embed are listed together; both `type` keys are listed; and the planning date and the journal link are listed together from either one

#### Scenario: The block's own document

- **WHEN** the caller asks at the `id::` value of a block in its own file, and no other place in that file names it
- **THEN** the list holds that value, marked as the declaration

#### Scenario: Plain text

- **WHEN** the caller asks in plain text or at `SCHEDULED`
- **THEN** the list is empty
