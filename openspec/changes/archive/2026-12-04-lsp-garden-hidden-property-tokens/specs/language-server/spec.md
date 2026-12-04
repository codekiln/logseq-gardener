## ADDED Requirements

### Requirement: Garden-hidden properties in the semantic tokens

The server SHALL pass the keys of the garden's `:block-hidden-properties` to the syntax tokens of a semantic tokens request, so a line whose key the garden hides is sent as `comment`, and SHALL use the setting as it was last read from `logseq/config.edn`.

#### Scenario: A key in the setting

- **WHEN** `logseq/config.edn` writes `:block-hidden-properties #{:secret}`, a block of `pages/Notes.md` writes `- Pick [[Pear]]`, then `secret:: 42` and `colour:: [[red]]`, and a client asks for its tokens
- **THEN** `[[Pear]]` is `class`, `secret:: 42` is `comment`, `colour` is `property` and `[[red]]` is `class`, in that order
