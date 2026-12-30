## ADDED Requirements

### Requirement: Report the editors that share the server

When the current buffer's `logseq_gardener` client is served by a shared server, `:checkhealth lsg` SHALL report, as information, that the garden's server is shared, its process id and the number of editors it serves, read from `lsg/status`. When the client serves alone, it SHALL say so as information.

#### Scenario: Two Neovims share the server

- **WHEN** two Neovims have pages of the fixture garden open and `:checkhealth lsg` runs in one of them
- **THEN** the report says, as information, that the garden's server is shared by 2 editors, with the server's process id

### Requirement: Start the client again after the shared server ends

When a `logseq_gardener` client exits with a non-zero status that no `:lsp stop`, `:lsp restart` or Neovim exit asked for, the plugin SHALL start the client again for the garden's open buffers. It SHALL do so at most once a minute for a garden; after a second exit within that minute it SHALL leave the buffers without a client.

#### Scenario: The shared server ends

- **WHEN** a page of the fixture garden is open and the shared server's process is ended
- **THEN** a new `logseq_gardener` client attaches to the page's buffer, and `lsg/status` answers from a new server

#### Scenario: The server ends twice in a minute

- **WHEN** the shared server is ended, the client starts again, and the new server is ended within a minute
- **THEN** the page's buffer has no `logseq_gardener` client
