## ADDED Requirements

### Requirement: Answer the live view's undo request

The plugin SHALL answer `lsg lsp`'s `lsg/undo` request by running `:undo`, or `:redo` when the request sets `redo`, in the buffer of the request's URI, whether or not a window shows it. It SHALL answer `{ applied = true }` when the buffer changed and `{ applied = false }` when it did not, such as when there is nothing to undo or the buffer is not loaded. The change reaches `lsg lsp` as the buffer's next change, as any edit does.

#### Scenario: Undo a change

- **WHEN** the buffer's last change replaced `- first` with `- first!` and the plugin receives `lsg/undo` for the buffer
- **THEN** the buffer holds `- first` again and the plugin answers `applied = true`

#### Scenario: Redo it

- **WHEN** the plugin then receives `lsg/undo` with `redo = true`
- **THEN** the buffer holds `- first!` and the plugin answers `applied = true`

#### Scenario: Nothing to undo

- **WHEN** the buffer has no change to undo and the plugin receives `lsg/undo`
- **THEN** the buffer is unchanged and the plugin answers `applied = false`
