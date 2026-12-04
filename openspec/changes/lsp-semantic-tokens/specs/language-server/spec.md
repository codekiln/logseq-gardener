## ADDED Requirements

### Requirement: Semantic tokens

The server SHALL advertise `semanticTokensProvider` with `full` support and a legend whose token types are `class`, `decorator`, `macro`, `property` and `number`, and SHALL answer `textDocument/semanticTokens/full` with one token for each syntax token the index lists for the document: `class` for a page, `decorator` for a tag, `macro` for a block, `property` for a property key and `number` for a planning date. A token that would span lines SHALL be left out. For a document the index does not hold the answer SHALL be null.

#### Scenario: Links, a tag, a block reference, a property and a date

- **WHEN** `pages/Notes.md` writes `type:: note`, `[[Pear]]`, `#fruit`, a block reference and `SCHEDULED: <2026-12-04 Fri>`, and a client asks for its tokens
- **THEN** the answer marks `type` as `property`, `[[Pear]]` as `class`, `#fruit` as `decorator`, the reference as `macro` and `<2026-12-04 Fri>` as `number`, in that order

#### Scenario: A document the index does not hold

- **WHEN** a client asks for the tokens of a file the index does not hold
- **THEN** the answer is null
