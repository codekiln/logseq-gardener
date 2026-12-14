## ADDED Requirements

### Requirement: Run user journeys in headless Neovim

`mise run lsp:journeys [garden]` SHALL build the release binary, copy the garden to a temporary folder, write the Neovim configuration from `lsg/How To/Edit a Garden in Neovim` to an `init.lua`, and run each journey in `tests/journeys/*.lua` in headless Neovim against that copy. Each journey SHALL take the names it needs from the garden's latest journals, by the kind of name, and SHALL NOT hand-pick them. It SHALL mark each step pass, fail or untested, SHALL leave the source garden unchanged, and with `--check` SHALL exit 1 when a step fails.

#### Scenario: Link a page I already link to

- **WHEN** a journal links `[[Deno Deploy]]`, no file holds that page, and the journey types `[[Deno` into a page of the garden
- **THEN** the server offers a completion item labelled `Deno Deploy` with the detail `linked, no file yet`, accepting it writes `[[Deno Deploy]]` into the buffer, and go to definition opens a buffer at `pages/Deno Deploy.md`, which is not yet a file on disk

#### Scenario: A step that fails

- **WHEN** a sampled link-only name is left out of the completion items, or its definition opens nothing
- **THEN** `docs/parity/journeys.md` marks that step fail, names the sampled name, and `mise run lsp:journeys --check` exits 1
