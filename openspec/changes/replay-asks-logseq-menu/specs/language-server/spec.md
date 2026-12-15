## MODIFIED Requirements

### Requirement: Replay a garden's journals

`mise run lsp:replay <garden>` SHALL build the release binary and, for each page link, tag, `tags::` value and block reference in the garden's latest journals, ask `lsg lsp` for completion after the start of the name and after the whole name, and for definition and hover where the journal writes it. It SHALL report the misses by capability and kind of name, and the worst groups. It SHALL change no file of the garden, and with `--check` SHALL exit 1 on a miss. With `--logseq-menu` it SHALL read the Logseq 0.10.15 desktop app's `[[` menu for the text typed for each completion miss after `[[` or `#[[`, list each miss whose name that menu leaves out of its first `--top` items, with where the menu puts it, and SHALL NOT count such a miss.

#### Scenario: A name that only links write

- **WHEN** a journal links `[[Only/Linked]]`, no file holds that page, and the server offers no completion item for it
- **THEN** the report counts a completion miss under `link only` and lists `Only/Linked` in the worst groups

#### Scenario: Nothing missed

- **WHEN** a developer runs `mise run lsp:replay <garden> --check` and the server finds every name the garden's latest journals write
- **THEN** the task exits 0, and the garden's git status is the same as before the run

#### Scenario: A miss Logseq shares

- **WHEN** a developer runs `mise run lsp:replay <garden> --logseq-menu --check`, completion after `[[Ableton/Live/Keyshort/Move` leaves `Ableton/Live/Keyshort/Move-Focus-to-the-Device-View` out of its first ten items, and Logseq's menu for the same text lists it 12th
- **THEN** the report lists the name under the misses Logseq shares with `item 12`, does not count it, and the task exits 0 when nothing else is missed
