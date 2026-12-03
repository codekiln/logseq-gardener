## ADDED Requirements

### Requirement: Watch the assets folder

When the client supports dynamic registration of `workspace/didChangeWatchedFiles`, the server SHALL also register a watcher for `assets/**` beneath the garden root. Otherwise the server SHALL also watch the garden's `assets/` folder itself when the folder exists as the server starts.

#### Scenario: Read the registered watchers

- **WHEN** a client that supports dynamic registration reads the server's `client/registerCapability` request
- **THEN** the watchers hold the patterns `pages/**/*.md`, `journals/**/*.md`, `logseq/config.edn` and `assets/**`

### Requirement: Keep the warnings about asset files current

When a path beneath `assets/` is created, changed or deleted, the server SHALL compute again the problems of each open document and of each document it has published a non-empty list for, and SHALL send the new list for each document whose list changed.

#### Scenario: A missing asset file in an open page

- **WHEN** a client opens a page that holds `![photo](../assets/photo.png)` and `assets/photo.png` does not exist
- **THEN** it receives one diagnostic for the page with that image as its range, severity 2, the code `missing-asset` and the message `The asset file assets/photo.png does not exist`

#### Scenario: The file appears

- **WHEN** an open page shows a warning for `assets/photo.png`, another program writes that file and the client sends `workspace/didChangeWatchedFiles` for it
- **THEN** the client receives an empty list of diagnostics for the page

#### Scenario: A linked file is deleted

- **WHEN** an open page holds `![kept](../assets/kept.png)` without a warning, another program deletes that file and the client sends `workspace/didChangeWatchedFiles` for it
- **THEN** the client receives a warning for that image

#### Scenario: A linked file changes

- **WHEN** another program writes new contents to an asset file that an open page links to
- **THEN** the server sends no diagnostics

#### Scenario: The server watches by itself

- **WHEN** the client does not support dynamic registration, an open page shows a warning for `assets/photo.png` and another program writes that file
- **THEN** the client receives an empty list of diagnostics for the page within five seconds

### Requirement: Show the asset warning in the documented Neovim setup

The page `lsg/How To/Edit a Garden in Neovim` SHALL list the warning for a link to an asset file that does not exist among the problems the server marks. `mise run lsp:nvim-check` SHALL add an image whose file is missing to a fixture page with the documented configuration, and SHALL fail unless Neovim holds a warning with the code `missing-asset` on that line and the warning goes away after the file is written.

#### Scenario: Run the Neovim check

- **WHEN** a developer runs `mise run lsp:nvim-check`
- **THEN** the task prints the warning's message and that it went away when the file appeared
