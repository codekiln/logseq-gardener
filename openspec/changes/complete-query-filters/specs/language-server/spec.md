## ADDED Requirements

### Requirement: Answer completion of a query filter name

For `textDocument/completion` on a word typed right after a `(` inside a `{{query` that is open on the cursor's line, outside `[[`, `]]` and double quotes, the server SHALL answer with the filter names of Logseq 0.10.15's query builder and query parser, as the query text spells them, in this order when nothing is typed: `property`, `task`, `priority`, `page`, `between`, `sample`, `all-page-tags`, `namespace`, `page-tags`, `page-property`, `and`, `or`, `not`, `sort-by` ([`builder.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/query/builder.cljs#L11-L25), [`query_dsl.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_dsl.cljs#L377-L450)). Typed letters SHALL rank them as Logseq's fuzzy search does. Each item SHALL have the kind `Keyword`, an example of the filter as `detail`, and documentation that says what the filter matches. Its text edit SHALL replace the typed word with the name and a space, and a `)` when nothing but `}}` or the end of the line follows the word, with the cursor after the space when the client takes snippets; for `all-page-tags`, with no space and the cursor after the `)`. The page cases of the Logseq parity rule do not apply: filter names are not pages.

#### Scenario: Every filter after a bare parenthesis

- **WHEN** a buffer holds `- {{query (}}` with the cursor after the `(` and the client asks for completion
- **THEN** the items start with `property`, `task` and `priority`, end with `sort-by`, and the item `task` has the kind `Keyword` and the detail `(task TODO DOING)`

#### Scenario: A typed filter and its closing parenthesis

- **WHEN** a client that takes snippets applies the item `task` in `- {{query (ta}}` with the cursor after `ta`
- **THEN** the item inserts `task $0)`, and in `- {{query (ta)}}` it inserts `task `

#### Scenario: A nested filter

- **WHEN** a buffer holds `- {{query (and (task TODO) (pa}}` with the cursor after `pa` and the client asks for completion
- **THEN** the items include `page`, `page-tags` and `page-property`

#### Scenario: Outside a query

- **WHEN** a buffer holds `- See (ta` or `- {{query (task TODO)}} (ta` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no query filter

### Requirement: Answer completion of a query filter's values

For `textDocument/completion` on a word typed after a filter name and a space inside that filter's parentheses in a `{{query`, the server SHALL answer with the values Logseq 0.10.15's query builder lists for the filter ([`query-filter-picker`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query/builder.cljs#L120-L215)):

- `task` and `todo`: the markers `NOW`, `LATER`, `DOING`, `DONE`, `CANCELED`, `CANCELLED`, `IN-PROGRESS`, `TODO`, `WAIT`, `WAITING`, without those the clause already writes, in any letter case;
- `priority`: `A`, `B`, `C`, without those the clause already writes;
- `property`, `page-property` and `sort-by`, first value: the property keys the property key menu offers, written as the bare key;
- `property` and `page-property`, second value: the values the garden writes for that key, as Logseq's `get-property-values` lists them, each page a value names on its own and without `[[`, `]]` or `#`, written in double quotes when a value holds white space, `(`, `)` or `"`;
- `sort-by`, second value: `asc` and `desc`;
- `page`: the page names that `[[` offers for the typed text, written `[[name]]`;
- `namespace`: the namespace parents of the garden's page names, written `[[parent]]`;
- `page-tags`: the names pages write in their own `tags::`, the properties that open a page, as Logseq's `get-all-tagged-pages` lists them, written `[[name]]`, without those the clause already writes;
- `between`: `today`, `yesterday`, `tomorrow`, `-7d`, `-30d`, `-1y`, `+7d`, and, as the first value, also `created-at` and `last-modified-at`; after `created-at` or `last-modified-at`, also `now`;
- `sample`: the numbers 1 to 100.

`and`, `or`, `not` and `all-page-tags` SHALL get no values. Typed text SHALL rank the values as Logseq's fuzzy search does, except page names, which rank as after `[[`. A text edit SHALL replace the typed word.

For the pages it offers, `page` SHALL follow the page completion after `[[`, so the parity cases are those of that completion: a page with a file, a page only links, tags or a property value name, an alias, a namespace parent with no file, journals with and without a file, a name in a different letter case, hidden pages and Logseq's built-in and property pages each appear exactly as after `[[`. `namespace` lists a parent with no file and one with a file alike, because Logseq lists every page that is a namespace of another. `page-tags` lists only names a page's own `tags::` writes; a page that only a link or a block's `tags::` names is not a page tag.

#### Scenario: The task markers

- **WHEN** a buffer holds `- {{query (task TODO d}}` with the cursor after `d` and the client asks for completion
- **THEN** the items start with `DONE` and `DOING`, and `TODO` is not among them

#### Scenario: A property key and its value

- **WHEN** a garden writes `type:: book club`, `type:: novel` and `type:: [[Category]]`, and a buffer holds `- {{query (property ty}}`, then `- {{query (property type }}` with the cursor before `}}`
- **THEN** the first answer holds `type`, which inserts `type`, and the second holds `"book club"`, `novel` and `Category`

#### Scenario: Pages and namespace parents

- **WHEN** a garden has the pages `Fruit/Apple` and `Garden`, and a buffer holds `- {{query (page Gar}}`, then `- {{query (namespace Fr}}`
- **THEN** the first answer's item `Garden` inserts `[[Garden]]`, and the second's item `Fruit` inserts `[[Fruit]]`

#### Scenario: Dates and samples

- **WHEN** a buffer holds `- {{query (between -7d tod}}`, then `- {{query (between created-at }}`, then `- {{query (sample 1}}`
- **THEN** the first answer starts with `today`, the second holds `created-at`'s values `today` and `now`, and the third starts with `1`

#### Scenario: An operator takes clauses

- **WHEN** a buffer holds `- {{query (and ta}}` with the cursor after `ta` and the client asks for completion
- **THEN** the answer holds no items
