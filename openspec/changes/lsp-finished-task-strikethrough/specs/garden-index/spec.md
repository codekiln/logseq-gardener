## ADDED Requirements

### Requirement: The first line of a finished task among the syntax tokens

On the first line of a block whose task marker is `DONE`, `CANCELED` or `CANCELLED`, `IndexedDocument::syntax_tokens` SHALL mark every token as finished and SHALL add a finished `Text` token for each stretch of text between them, from the marker to the line's last character that is not white space. Tokens elsewhere SHALL NOT be finished.

#### Scenario: A finished task with a link

- **WHEN** `pages/Notes.md` writes `- DONE [#A] Pick [[Pear]]` and a `SCHEDULED:` line below it
- **THEN** `DONE`, `[#A]`, ` Pick ` as `Text` and `[[Pear]]` are finished tokens, and the date is not finished

#### Scenario: A task that is not finished

- **WHEN** the page writes `- TODO Eat [[Pear]]`
- **THEN** no token on that line is finished, and the line has no `Text` token
