## MODIFIED Requirements

### Requirement: Semantic tokens

The server SHALL advertise `semanticTokensProvider` with `full` support and SHALL answer `textDocument/semanticTokens/full` with one token per syntax token: `class` for a page, `decorator` for a tag, `macro` for a block, `property` for a property key, `number` for a planning date, `keyword` for a task marker and `enumMember` for a priority. The legend SHALL list those types in that order. It SHALL leave out a token that spans lines, and SHALL answer null for a file the index does not hold.

#### Scenario: Links, a tag, a block reference, a property and a date

- **WHEN** `pages/Notes.md` writes `type:: note`, `[[Pear]]`, `#fruit`, a block reference and `SCHEDULED: <2026-12-04 Fri>`, and a client asks for its tokens
- **THEN** the answer marks `type` as `property`, `[[Pear]]` as `class`, `#fruit` as `decorator`, the reference as `macro` and `<2026-12-04 Fri>` as `number`, in that order

#### Scenario: A document the index does not hold

- **WHEN** a client asks for the tokens of a file the index does not hold
- **THEN** the answer is null

#### Scenario: A task marker and a priority

- **WHEN** the page writes `- DOING [#B] Pick`, and a client asks for its tokens
- **THEN** the answer marks `DOING` as `keyword` and `[#B]` as `enumMember`
