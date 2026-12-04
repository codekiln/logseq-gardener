## ADDED Requirements

### Requirement: Hover on a namespace macro

`textDocument/hover` at a position inside a `{{namespace …}}` macro whose argument names a namespace SHALL answer with Markdown content that starts with `Namespace **<name>**`, where the name is the namespace page's title or the argument as written when no page has it, followed by a nested list of the pages under the namespace, each labelled by its last segment, in Logseq's order. A namespace parent without a file SHALL be listed. The range SHALL cover the macro from `{{` through `}}`. The argument SHALL be read without a link's brackets and in any letter case.

#### Scenario: A namespace with nested pages

- **WHEN** the garden holds `Fruit/Apple`, `Fruit/Apple/Red Delicious` and `Fruit/Pear`, and a client hovers `{{namespace Fruit}}`
- **THEN** the value is `Namespace **Fruit**`, a blank line, and `- Apple`, `  - Red Delicious`, `- Pear` on lines of their own

#### Scenario: A link in another letter case

- **WHEN** a client hovers `{{namespace [[fruit/apple]]}}`
- **THEN** the value is `Namespace **Fruit/Apple**`, a blank line, and `- Red Delicious`

#### Scenario: A namespace with no pages

- **WHEN** a client hovers `{{namespace Nuts}}` and no page starts with `Nuts/`
- **THEN** the value is `Namespace **Nuts**`, a blank line, and `No pages are under this namespace.`

#### Scenario: A macro without an argument

- **WHEN** a client hovers `{{namespace}}`
- **THEN** the answer is null

### Requirement: Find references on a namespace macro

`textDocument/references` at a position inside a `{{namespace …}}` macro whose argument names a namespace SHALL answer, in place of page references, with the start of the file of each page under the namespace, in the order hover lists them. A namespace parent without a file SHALL have no location.

#### Scenario: Pages under a namespace

- **WHEN** a client asks for references on `{{namespace Fruit}}` in the garden of the hover scenarios
- **THEN** the answer holds the starts of `pages/Fruit___Apple.md`, `pages/Fruit___Apple___Red Delicious.md` and `pages/Fruit___Pear.md`, in that order

#### Scenario: A namespace with no pages

- **WHEN** a client asks for references on `{{namespace Nuts}}`
- **THEN** the answer is an empty list
