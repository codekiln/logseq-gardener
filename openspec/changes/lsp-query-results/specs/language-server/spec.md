## ADDED Requirements

### Requirement: Find references on a query

`textDocument/references` at a position inside a `{{query …}}` macro SHALL answer with the locations of the index's query matches, in the negotiated position encoding, in place of page references. For a query that does not parse, the server SHALL answer with an error and send a `window/showMessage` warning that holds the parse error.

#### Scenario: A query for blocks

- **WHEN** a client asks for references on `{{query (task TODO)}}` in the fixture garden
- **THEN** the answer is the line `- TODO buy more [[fruit/apple]]` of `journals/2026_01_02.md`

#### Scenario: A query for pages

- **WHEN** a client asks for references on `{{query (page-property type [[Category]])}}`
- **THEN** the answer is the start of `pages/Fruit.md` and of `pages/Recipes.md`

#### Scenario: A query that does not parse

- **WHEN** a client asks for references on `{{query (and [[Fruit/Pear]]}}`
- **THEN** the server answers with an error whose message starts with `lsg lsp could not run the query`

#### Scenario: An empty query

- **WHEN** a client asks for references on `{{query }}`
- **THEN** the answer is an empty list
