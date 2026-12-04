## ADDED Requirements

### Requirement: The Logseq syntax of one document

`IndexedDocument::syntax_tokens` SHALL return, in source order, one token for each occurrence and each planning date of the document, with its kind: `Page` for a page link, a page embed and a page name in a property value; `Tag` for a tag; `Block` for a block reference, a block embed and an `id::` value; `PropertyKey` for a property key; and `PlanningDate` for the `<…>` date of a `SCHEDULED:` or `DEADLINE:` line. A token that starts inside the one before it SHALL be left out, so no two tokens overlap.

#### Scenario: Every kind in one page

- **WHEN** `pages/Notes.md` writes `alias:: Notebook`, `tags:: [[Fruit]], food`, `[[Fruit/Apple]]`, `#red`, `[label]([[Pear]])`, a block reference, a block embed, `{{embed [[Pear]]}}`, an `id::` line and `SCHEDULED: <2026-01-02 Fri>`
- **THEN** the tokens are, in that order, each key and page name of the two property lines, the link, the tag, the labelled link as `Page`, the reference and the embed as `Block`, the page embed as `Page`, the `id` key and its value as `Block`, and the planning date

#### Scenario: Code

- **WHEN** the page writes `[[code]]` inside backticks
- **THEN** no token marks it
