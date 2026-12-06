## ADDED Requirements

### Requirement: Open the journal after or before a document's journal

`lsg.openJournal` SHALL read `next` and `previous` in any letter case as its first argument, with an optional second argument holding a document's URI. The day SHALL be the one after or before the date of that document's journal, read from its file name in `:journal/file-name-format` whether or not the file exists. When the document is no journal or no URI is given, the day SHALL be the one after or before today.

#### Scenario: From a journal with a file

- **WHEN** a client runs `lsg.openJournal` with `next` and the URI of `journals/2026_01_02.md`
- **THEN** the answer's `uri` is that of `journals/2026_01_03.md`

#### Scenario: From a journal without a file

- **WHEN** a client runs `lsg.openJournal` with `previous` and the URI of `journals/2026_03_01.md`, which has no file
- **THEN** the answer's `uri` is that of `journals/2026_02_28.md`

#### Scenario: From a page

- **WHEN** a client runs `lsg.openJournal` with `next` and the URI of `pages/Recipes.md`
- **THEN** the answer equals the answer for `tomorrow`

### Requirement: Neovim steps to the next and previous journal

The documentation page's journal configuration SHALL map `]j` and `[j` to `lsg.openJournal` with `next` and `previous` and the current buffer's URI. `mise run lsp:nvim-check` SHALL fail unless those keys open the journal of the day after and before the one in the current buffer, including a journal without a file.

#### Scenario: Stepping from a journal without a file

- **GIVEN** the current buffer is `journals/2026_01_04.md`, which has no file
- **WHEN** the check presses `]j`, then `[j`
- **THEN** the current buffer is `journals/2026_01_05.md`, then `journals/2026_01_04.md`
