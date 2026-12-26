## ADDED Requirements

### Requirement: The namespace command

The server SHALL list `lsg.namespace` among its commands. Run with an object that holds a page `name` or a `textDocument`, it SHALL answer with the page's `name` as Logseq shows it, its `parent`, or null for a page with no `/` in its name, and its `children`, the pages one level under it in the order of the Hierarchy. Each page in the answer SHALL carry `name`, the `uri` of its file or of the file Logseq would create, and `exists`; each child SHALL also carry `under`, the number of pages below it. The name SHALL match without regard to letter case, and a page whose first namespaced alias places it in a namespace SHALL be answered by that alias's place. A journal or a name the garden does not know SHALL get null.

#### Scenario: A namespace with no file

- **WHEN** a client runs `lsg.namespace` with `{ "name": "fruit/citrus" }` and only links name `Fruit/Citrus/Lemon` and `Fruit/Citrus/Lime`
- **THEN** the answer's `parent` is `Fruit`, its `children` are `Fruit/Citrus/Lemon` and `Fruit/Citrus/Lime` with `exists` false, and no file is written

#### Scenario: A page from its document

- **WHEN** a client runs `lsg.namespace` with the text document `pages/Fruit___Apple.md`
- **THEN** the answer's `name` is `Fruit/Apple` and its `parent` is `Fruit` with `exists` true

#### Scenario: A journal

- **WHEN** a client runs `lsg.namespace` with a journal's text document
- **THEN** the answer is null
