## ADDED Requirements

### Requirement: Evaluate the query at an offset

The index SHALL find the `{{query …}}` macro whose braces hold an offset, or that ends at the offset, on the offset's line, with the macro name read in any letter case, and SHALL evaluate its text with the shared simple query evaluator over every document of the garden. Pages SHALL be keyed by the page a name leads to, so a page without a file can be named. The answer SHALL list the first line of each matching block, from its bullet to the end of the line, or the start of each matching page's file, in the evaluator's order. It SHALL leave out the query's own block and any block whose parent block also matches. A query that does not parse SHALL answer with the parse error.

#### Scenario: A query for a page

- **WHEN** the index evaluates `{{query [[Fruit/Pear]]}}` in the fixture garden
- **THEN** the answer holds `- [[Fruit/Pear]]` in `pages/Fruit.md` and leaves out its nested block `also called [[Pyrus]]`

#### Scenario: An offset outside a query

- **WHEN** the offset is on `{{embed [[z]]}}` or before the query's first brace
- **THEN** the index finds no query

### Requirement: Read changed documents before a query

The index SHALL keep the references a query reads between queries. Before a query it SHALL read again each document marked as changed since the last query, and SHALL read every document again when a marked document's title or aliases changed or every document was marked.

#### Scenario: An edited buffer

- **WHEN** a buffer of `pages/Fruit.md` changes `[[Fruit/Pear]]` to `[[Fruit/Quince]]` and the query runs again
- **THEN** the answer leaves out that line and holds `also called [[Pyrus]]`

#### Scenario: A changed alias

- **WHEN** a buffer of `pages/Fruit___Pear.md` changes `alias:: Pyrus` to `alias:: Perry` and the query runs again
- **THEN** the answer leaves out `Used [[Pyrus]] from the market` in `journals/2026_01_02.md`
