## ADDED Requirements

### Requirement: Replay a garden's journals

`mise run lsp:replay <garden>` SHALL build the release binary and, for each page link, tag, `tags::` value and block reference in the garden's latest journals, ask `lsg lsp` for completion after the start of the name and after the whole name, and for definition and hover where the journal writes it. It SHALL report the misses by capability and kind of name, and the worst groups. It SHALL change no file of the garden, and with `--check` SHALL exit 1 on a miss.

#### Scenario: A name that only links write

- **WHEN** a journal links `[[Only/Linked]]`, no file holds that page, and the server offers no completion item for it
- **THEN** the report counts a completion miss under `link only` and lists `Only/Linked` in the worst groups

#### Scenario: Nothing missed

- **WHEN** a developer runs `mise run lsp:replay <garden> --check` and the server finds every name the garden's latest journals write
- **THEN** the task exits 0, and the garden's git status is the same as before the run
