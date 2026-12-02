## MODIFIED Requirements

### Requirement: Answer completion requests

For `textDocument/completion` the server SHALL read the open buffer's current text, or the indexed file's text when the document is not open, find the completion context at the position, and answer with the index's candidates for it on the local date of the computer the server runs on. It SHALL answer with an empty list where there is no context and for a document it has no text for.

Each item SHALL carry:

- a `label`: the page name, alias, block text, property key or property value;
- a `textEdit` whose range is the context's replaced range in the negotiated position encoding and whose text is the candidate's inserted text;
- a `filterText` that the typed text matches: the name for a page, alias, key or value, the block's text for a block, and the typed text itself for a journal offered because the typed text spells its date or starts the word for its day;
- a `sortText` that orders the items by rank;
- a `kind`, a description naming the page for an alias and for a block, and the `detail` `today`, `tomorrow` or `yesterday` for a journal offered for that day.

The server SHALL return at most 100 items for one request and SHALL set `isIncomplete` when the index reports a partial list.

#### Scenario: A page link with an auto-inserted closing pair

- **WHEN** a buffer holds `- [[Fru]]` with the cursor after `Fru` and the client asks for completion
- **THEN** the item `Fruit/Apple` has a text edit that replaces `Fru]]` with `Fruit/Apple]]`

#### Scenario: Each trigger

- **WHEN** a client asks for completion after `[[`, `#`, `((`, at a property key and after `key::`
- **THEN** the answers hold page names, page names, blocks, property keys and property values

#### Scenario: An alias item

- **WHEN** a client asks for completion after `[[Pom`
- **THEN** the item `Pomme` names `Fruit/Apple` in its description and inserts `Pomme]]`

#### Scenario: A buffer the garden has no file for

- **WHEN** a client opens a new, empty buffer under `pages/`, types `[[Fru` and asks for completion
- **THEN** the answer holds `Fruit/Apple`

#### Scenario: Prose

- **WHEN** a client asks for completion at the end of `- An apple is red`
- **THEN** the answer holds no items

#### Scenario: Today's journal

- **WHEN** a client asks for completion after `[[today`
- **THEN** the first item's label is the title of the local date's journal, its `detail` is `today`, its `filterText` is `today` and it inserts the title and `]]`

## ADDED Requirements

### Requirement: Answer the journal command

The `initialize` response SHALL list `lsg.openJournal` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command, the server SHALL answer with the journal's `uri`, which is its file or the file Logseq would create, its `title` and whether the file `exists`. It SHALL create no file.

#### Scenario: A journal with a file

- **WHEN** a client runs `lsg.openJournal` with `2026-01-02` in the fixture garden
- **THEN** the answer holds the URI of `journals/2026_01_02.md`, the title `Jan 2nd, 2026` and `exists` true

#### Scenario: A journal without a file

- **WHEN** a client runs `lsg.openJournal` with `Jan 4th, 2026`
- **THEN** the answer holds the URI of `journals/2026_01_04.md` and `exists` false, and the garden holds no such file afterwards

### Requirement: Name the day of the journal command

`lsg.openJournal` SHALL read one optional string argument: `today`, `tomorrow` or `yesterday` in any letter case, by the local date, or a date in a format Logseq accepts. Without an argument the day SHALL be today. The server SHALL answer with an error for an argument that names no day.

#### Scenario: The words for a day

- **WHEN** a client runs `lsg.openJournal` with no argument, with `yesterday` and with `tomorrow`
- **THEN** the three answers name three days in a row, and the answer without an argument equals the answer for `today`

#### Scenario: An argument that names no day

- **WHEN** a client runs `lsg.openJournal` with `someday`
- **THEN** the server answers with an error and sends no `window/showDocument`

### Requirement: Show the journal in the editor

When the client supports `window/showDocument`, the server SHALL send that request for `lsg.openJournal` with the journal's `uri` and `takeFocus` set. For a client without that support it SHALL send no such request.

#### Scenario: A client that shows documents

- **WHEN** a client that supports `window/showDocument` runs `lsg.openJournal` with `2026-01-02`
- **THEN** the server sends `window/showDocument` with the URI of `journals/2026_01_02.md` and `takeFocus` true

#### Scenario: A client that shows no documents

- **WHEN** the client's capabilities leave out `window.showDocument.support`
- **THEN** the server answers with the `uri` and sends no `window/showDocument`

### Requirement: Neovim opens a day's journal

The documentation page SHALL give a Neovim user command that runs `lsg.openJournal`. `mise run lsp:nvim-check` SHALL run that command with the documented configuration and fail unless Neovim shows the journal of a date with a file, of a date without one, of today and of tomorrow, and creates no file.

#### Scenario: The check opens journals

- **WHEN** the task runs `:LsgJournal 2026-01-04` in the fixture garden
- **THEN** the current buffer is `journals/2026_01_04.md`, and the garden holds no such file
