## ADDED Requirements

### Requirement: Macros among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL add a `Macro` token for the opening braces and name of each macro the parser reads, such as `{{query` or `{{{renderer`, and one for its closing braces. The `Page` or `Block` token of an embed SHALL cover only the link inside it. A macro inside inline code or a code block SHALL add no token.

#### Scenario: A query and a page embed

- **WHEN** `pages/Notes.md` writes `- {{query (task TODO)}} and {{embed [[Pear]]}}`
- **THEN** the tokens are `{{query` and `}}` as `Macro`, then `{{embed` as `Macro`, `[[Pear]]` as `Page` and `}}` as `Macro`

#### Scenario: Three braces and code

- **WHEN** the page writes ``- {{{Renderer :todo}}} `{{video x}}` ``
- **THEN** `{{{Renderer` and `}}}` are `Macro` tokens, and the macro inside inline code adds none
