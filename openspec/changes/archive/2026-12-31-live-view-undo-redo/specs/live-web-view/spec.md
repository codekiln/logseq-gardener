## ADDED Requirements

### Requirement: Undo and redo from the browser

In the live view, `Mod+Z` SHALL undo the last change to the page and `Mod+Shift+Z` or `Mod+Y` SHALL redo it, where `Mod` is Command on macOS and Control elsewhere, as Logseq 0.10.15 binds `:editor/undo` and `:editor/redo` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L334-L338)). The keys SHALL work in the block editor and outside it, and SHALL leave other text fields, such as a plugin's input, to the browser.

The browser SHALL send the page version it shows, and `lsg lsp` SHALL send an `lsg/undo` request, with the buffer's URI and `redo` set for a redo, to the editor that made that version, so the browser and Neovim share one history. The result SHALL settle as an edit does:

- `landed` with the page version that holds the change, when that editor's next change to the buffer arrives;
- `stale` when the browser names an older version, or `closed` when no editor has the page open, without asking an editor;
- `nothing` when the editor answers `applied: false`, because it has no change to undo or redo; the browser SHALL show nothing for it, as Logseq does;
- `unsupported` when the editor answers with an error or with anything but `applied`, as Neovim without lsg's plugin does; the browser SHALL say that undo in the live view needs lsg's Neovim plugin;
- `timeout` when no change arrives in time.

In the block editor, the browser SHALL first send the editor's text when it changed, as Logseq's `undo!` saves the block before it undoes ([`history.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/history.cljs#L40-L63)), and close the editor, and then undo or redo once that edit has landed. When the edit doesn't land, the browser SHALL report why beside the block and SHALL NOT undo, since an undo then would take back an older change. A redo after changed text therefore finds nothing to redo, as in Neovim after typing.

Undo and redo change one page's text and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Undo a block moved in the browser

- **WHEN** the person moves a block up with the outline keys and then presses `Mod+Z` outside the block editor
- **THEN** `lsg lsp` sends `lsg/undo` for the page's buffer to the editor that made the shown version, the editor's next change settles the request as `landed` with the new page version, and the browser draws the block back in its place

#### Scenario: Redo

- **WHEN** the person presses `Mod+Shift+Z` or `Mod+Y` after an undo
- **THEN** `lsg lsp` sends `lsg/undo` with `redo: true`

#### Scenario: Undo in the block editor saves the text first

- **WHEN** the person changes a block's text in the editor and presses `Mod+Z`
- **THEN** the browser sends the text as an edit, closes the editor, and once the edit lands sends the undo, which takes the text back

#### Scenario: A save that doesn't land

- **WHEN** the person changes a block's text in the editor and presses `Mod+Z`, and the text edit settles as `stale`
- **THEN** the browser reports `stale` beside the block and sends no undo

#### Scenario: Nothing to undo

- **WHEN** the editor answers the request with `applied: false`
- **THEN** the result is `nothing` and the browser shows no message

#### Scenario: An editor without the plugin

- **WHEN** the editor answers the request with an error
- **THEN** the result is `unsupported` and the browser says undo needs lsg's Neovim plugin

#### Scenario: An older version

- **WHEN** the browser names a page version older than the latest
- **THEN** the result is `stale` and no editor receives a request
