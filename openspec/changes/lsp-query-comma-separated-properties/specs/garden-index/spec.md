## ADDED Requirements

### Requirement: Query matches read the garden's comma-separated keys

When the index evaluates a `{{query …}}` or a `#+BEGIN_QUERY` block, a block SHALL refer to each page named in the value of a property whose key, in lower case, is in `comma_separated_properties`, read as a `tags::` value is read. After `logseq/config.edn` changes those keys, the next query SHALL use the new keys.

#### Scenario: A name under a listed key

- **WHEN** the garden's setting lists `authors`, `pages/Notes.md` writes `authors:: Ann Lee, Bo Chen` under a block, and the index evaluates `{{query [[Ann Lee]]}}`
- **THEN** the answer holds the block in `pages/Notes.md`

#### Scenario: The key added after the server started

- **WHEN** `logseq/config.edn` first lists no keys, the query answers without `pages/Notes.md`, and the file then adds `authors` to `:property/separated-by-commas`
- **THEN** the next answer holds the block in `pages/Notes.md`
