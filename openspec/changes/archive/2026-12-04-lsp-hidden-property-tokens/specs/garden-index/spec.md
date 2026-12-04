## MODIFIED Requirements

### Requirement: The Logseq syntax of one document

`IndexedDocument::syntax_tokens` SHALL return, in source order, one token for each occurrence and each planning date of the document, with its kind: `Page` for a page link, a page embed and a page name in a property value; `Tag` for a tag; `Block` for a block reference and a block embed; `PropertyKey` for a property key; and `PlanningDate` for the `<…>` date of a `SCHEDULED:` or `DEADLINE:` line. A token that starts inside the one before it SHALL be left out, so no two tokens overlap.

#### Scenario: Every kind in one page

- **WHEN** `pages/Notes.md` writes `alias:: Notebook`, `tags:: [[Fruit]], food`, `[[Fruit/Apple]]`, `#red`, `[label]([[Pear]])`, a block reference, a block embed, `{{embed [[Pear]]}}`, an `id::` line and `SCHEDULED: <2026-01-02 Fri>`
- **THEN** the tokens are, in that order, each key and page name of the two property lines, the link, the tag, the labelled link as `Page`, the reference and the embed as `Block`, the page embed as `Page`, the `id::` line as `HiddenProperty`, and the planning date

#### Scenario: Code

- **WHEN** the page writes `[[code]]` inside backticks
- **THEN** no token marks it

## ADDED Requirements

### Requirement: Hidden properties among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL mark each property line whose key, in lower case, is one Logseq 0.10.15 hides from the reader, such as `id`, `custom-id`, `collapsed`, `heading`, `background-color`, `created-at` or `done`, as one `HiddenProperty` token from the key to the end of the value, and SHALL leave out every other token inside that range.

#### Scenario: Hidden and shown properties

- **WHEN** a block of `pages/Notes.md` writes `collapsed:: true`, `Heading:: 2`, `background-color:: [[red]]` and `colour:: [[red]]`
- **THEN** each of the first three lines is one `HiddenProperty` token, and `colour` is a `PropertyKey` token followed by `[[red]]` as `Page`

#### Scenario: A hidden property with no value

- **WHEN** a block writes `created-at::`
- **THEN** `created-at::` is one `HiddenProperty` token
