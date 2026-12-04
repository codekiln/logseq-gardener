## ADDED Requirements

### Requirement: Task markers and priorities among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL also return a `TaskMarker` token for the task marker that starts a block's first line, after the bullet and a heading's `#` marks, and a `Priority` token for the `[#A]`, `[#B]` or `[#C]` that follows the marker and its white space, or that starts the first line of a block without a marker. A marker or a priority elsewhere in the block SHALL get no token.

#### Scenario: A task with a priority

- **WHEN** `pages/Notes.md` writes `- TODO [#A] Pick [[Pear]]`
- **THEN** the tokens are `TODO` as `TaskMarker`, `[#A]` as `Priority` and `[[Pear]]` as `Page`

#### Scenario: A heading task and a priority without a marker

- **WHEN** the page writes `- ## DONE Pick` and `- [#C] Wash`
- **THEN** `DONE` is a `TaskMarker` and `[#C]` is a `Priority`

#### Scenario: Words that are no marker

- **WHEN** the page writes `- TODOS later` and `- Pick TODO now`
- **THEN** no token marks `TODOS` or `TODO`
