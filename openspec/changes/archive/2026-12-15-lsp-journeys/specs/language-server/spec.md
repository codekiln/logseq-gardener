## ADDED Requirements

### Requirement: Run journeys in headless Neovim

`mise run lsp:journeys <garden>` SHALL build the release binary and run headless Neovim with the Neovim guide's setup on a copy of the garden. For each name it samples from the garden's latest journals, it SHALL open today's journal with `:LsgJournal`, type `[[` and the start of the name, keep typing until the page is in the first ten completion items, accept the item, and go to its definition. It SHALL report each step as passed or failed, and with `--check` SHALL exit 1 when a checked step fails.

#### Scenario: Link a page and follow the link

- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`
- **THEN** each sampled name's line reads `- [[name]]` after the item is accepted, go to definition opens a file inside the garden, and the task exits 0

#### Scenario: The garden is left unchanged

- **WHEN** the task finishes on a garden
- **THEN** the garden's git status is the same as before the run
