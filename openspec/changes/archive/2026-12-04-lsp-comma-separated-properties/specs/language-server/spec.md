## ADDED Requirements

### Requirement: The garden's comma-separated keys in the server

The server SHALL read the bare names in the values of the keys in the garden's `:property/separated-by-commas` as page names in every request, as it reads `tags::` values, using the setting as it was last read from `logseq/config.edn`. After it reads the settings again, the server SHALL send `workspace/semanticTokens/refresh` once when those keys changed, a document is open, and the client announces `workspace.semanticTokens.refreshSupport`.

#### Scenario: Definition and tokens of a listed key

- **WHEN** `logseq/config.edn` writes `:property/separated-by-commas #{:authors}`, a block of `pages/Notes.md` writes `authors:: Ann Lee, Bo Chen`, and `pages/Ann Lee.md` exists
- **THEN** the definition of `Ann Lee` is `pages/Ann Lee.md`, and the tokens of the line are `authors` as `property`, then `Ann Lee` and `Bo Chen` as `class`

#### Scenario: The setting changes while a page is open

- **WHEN** a client with `refreshSupport` has `pages/Notes.md` open and `logseq/config.edn` comes to write `:property/separated-by-commas #{:authors}`
- **THEN** the server sends `workspace/semanticTokens/refresh` once, and the next tokens of `authors:: Ann Lee` hold `Ann Lee` as `class`
