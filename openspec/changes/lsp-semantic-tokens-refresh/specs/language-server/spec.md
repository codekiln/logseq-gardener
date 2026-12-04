## ADDED Requirements

### Requirement: Ask the client to fetch semantic tokens again

When a change to `logseq/config.edn` makes the server read the garden again and the garden's hidden properties differ from the ones before, the server SHALL send one `workspace/semanticTokens/refresh` request, provided a document is open. The server SHALL send the request only to a client whose `initialize` request announces `workspace.semanticTokens.refreshSupport`.

#### Scenario: A key added to the hidden properties

- **WHEN** a client has `pages/Notes.md` open, which writes `secret:: 42`, and `logseq/config.edn` changes to `{:block-hidden-properties #{:secret}}`
- **THEN** the server sends one `workspace/semanticTokens/refresh`, and the tokens of `pages/Notes.md` give `secret:: 42` as `comment`

#### Scenario: A change that leaves the hidden properties alone

- **WHEN** `logseq/config.edn` then changes in another setting only
- **THEN** the server sends no further `workspace/semanticTokens/refresh`

#### Scenario: A client that cannot fetch tokens again

- **WHEN** the client's `initialize` does not announce `workspace.semanticTokens.refreshSupport` and the hidden properties change
- **THEN** the server sends no `workspace/semanticTokens/refresh`
