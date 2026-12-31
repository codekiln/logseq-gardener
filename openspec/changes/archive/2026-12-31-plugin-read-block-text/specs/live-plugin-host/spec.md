## ADDED Requirements

### Requirement: Reading a block's text

In the live web view, the host SHALL provide `host.text(block)`, which returns a promise of the named block's own text as the editor's buffer holds it, unsaved changes included. The text SHALL be the block's text without its bullet or indentation, with its continuation lines and property lines and without its children: the text that `host.edit` replaces for that name. When the name has no `uuid` and its `version` is older than the page's, the promise SHALL settle with `{ found: false, reason: "stale" }` without asking the server. Otherwise the host SHALL resolve a `uuid` to the block's current line, ask the live view's server for the block's text at that line and version, and settle with `{ found: true, content, block }`, where `block` is `{ uuid: null, line, version }` for the line and version read, so that `host.edit` with it settles as `stale` after any later change to the page. The promise SHALL settle with `{ found: false, reason: "stale" }` without asking the server when a `uuid` names no block on the page, and SHALL settle with `stale` when the version is no longer the page's, the line holds no block or no editor has the page open. It SHALL settle with `{ found: false, reason: "refused" }` when the server refuses the request or does not answer.

#### Scenario: Read, change part, write back

- **WHEN** a block of the page Fruit has the source `TODO Call [[Fruit]] about ((6512a0f4-0000-4000-8000-000000000002))` with a `priority:: high` property line, and a plugin reads it with `host.text`, replaces `TODO` with `DONE` and passes the result to `host.edit` with the name `host.text` returned
- **THEN** the edit lands and the Neovim buffer holds `DONE Call [[Fruit]] about ((6512a0f4-0000-4000-8000-000000000002))` with the `priority:: high` line, every other character unchanged

#### Scenario: Unsaved text

- **WHEN** the person types in a block in Neovim without saving, and a plugin then reads the block with its name from the change event
- **THEN** `content` holds the typed text, not the text in the file

#### Scenario: A name from an older version

- **WHEN** a plugin calls `host.text` with a name that has no `uuid` and a version older than the page's
- **THEN** the promise settles with `found: false` and reason `stale`, and the server receives no request

#### Scenario: A block with an id moved

- **WHEN** a plugin holds the name of a block with an `id::`, the person adds a line above the block, and the plugin calls `host.text` with the old name
- **THEN** the promise settles with `found: true`, the block's text and the name `{ uuid: null }` with the block's new line and the page's current version

#### Scenario: Typing between the read and the edit

- **WHEN** a plugin reads a block that has an `id::`, the person then types in that block, and the plugin calls `host.edit` with the name `host.text` returned
- **THEN** the promise settles with `landed: false` and reason `stale`, Neovim receives no request, and the typing stays
