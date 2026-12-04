## ADDED Requirements

### Requirement: Highlights among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL add `Highlight` tokens that cover each `^^text^^` or `==text==` the parser reads as a highlight, delimiters included, between the other tokens inside it. A highlight inside inline code or a code block SHALL add no token.

#### Scenario: A highlight that holds a link

- **WHEN** `pages/Notes.md` writes `- ^^ripe [[Pear]] now^^ ==soon==`
- **THEN** the tokens are `^^ripe ` as `Highlight`, `[[Pear]]` as `Page`, ` now^^` as `Highlight` and `==soon==` as `Highlight`

#### Scenario: Delimiters that Logseq does not read

- **WHEN** the page writes `^^ no^^` and `` `==code==` ``
- **THEN** neither adds a token
