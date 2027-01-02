## Purpose

In the live web view, which follows a page as someone edits it in Neovim, site plugins hear about each change to the open page, name a block by its `id::` or its first line, and can ask Neovim to change, add or remove a block. Plugins written for the published site's API version 1 keep working there without changes.
## Requirements
### Requirement: Page change events

In the live web view, after the host updates the open page's `<main>` for a change from the editor and sets up `lsg`'s page initializers on what changed, the host SHALL call each listener registered with `host.onPageChanged(listener)` once, with `page` (`id`, `title`, `url`), `main`, the page's new `version` and `blocks`. Each entry in `blocks` SHALL hold the block's name, `change` (`added`, `changed` or `removed`), the block's new `element` (`null` when removed) and a `signal`. A block's signal SHALL abort when that block changes again, when it is removed, and before the reader leaves the page. `onPageChanged` SHALL return a function that removes the listener. The live view SHALL never offer a reload because the page changed.

#### Scenario: One block changes

- **WHEN** a plugin has registered an `onPageChanged` listener and the person changes the text of one block in Neovim
- **THEN** the listener runs once with that block as `changed`, its new element and the page's new version, and no notice offers a reload

#### Scenario: A block's old work ends

- **WHEN** a plugin starts a timer with a changed block's signal and the person then changes that block again
- **THEN** the first signal aborts and the second change carries a new signal for the block

#### Scenario: A removed block

- **WHEN** the person deletes a block
- **THEN** the listener receives the block as `removed` with `element` `null`, and its last signal aborts

#### Scenario: Unchanged blocks keep their signal

- **WHEN** a plugin holds a block's signal and the person changes a different block
- **THEN** the held signal stays unaborted

### Requirement: Version 1 plugins in the live view

In the live web view, while any active plugin has an `onPageAdopted` listener and no `onPageChanged` listener, the host SHALL replace `<main>` with a new element drawn as the server sent it on each change to the open page, SHALL rerun `lsg`'s page initializers on it with a new signal that SHALL abort before the next rerun, SHALL call again the `onPageAdopted` listeners of each such plugin, after aborting the signal it gave that plugin's previous call and with a new signal, and SHALL report every block as `changed` to `onPageChanged` listeners. When no such plugin is active, the host SHALL update only the changed blocks. Each plugin SHALL receive its own `onPageAdopted` signal, and the signal of a plugin with an `onPageChanged` listener SHALL stay unaborted until the reader leaves the page. The host SHALL keep every plugin's persistent regions across changes.

#### Scenario: A version 1 plugin redraws

- **WHEN** a plugin written for API version 1, which registers only `onPageAdopted`, marks blocks in `<main>`, and the person changes a block in Neovim
- **THEN** the plugin's listener runs again on the updated `<main>` with a new signal, and its previous signal is aborted

#### Scenario: A recording keeps playing

- **WHEN** a version 1 plugin's persistent region holds a playing `<audio>` element and the person changes a block
- **THEN** the same `<audio>` element keeps playing

#### Scenario: A plugin that listens for changes

- **WHEN** a plugin has registered an `onPageChanged` listener and the person changes a block
- **THEN** the host calls its `onPageChanged` listener, does not call its `onPageAdopted` listener again, and the signal from its `onPageAdopted` call stays unaborted

#### Scenario: A version 1 plugin's marks stay single

- **WHEN** a version 1 plugin adds a marker element to every block and the person changes one block
- **THEN** each block holds exactly one marker

### Requirement: Block names in the live view

In the live web view, `host.block(element)` SHALL return `{ uuid, line, version }` for the block that holds `element`, and `null` for an element outside every block. `uuid` SHALL be the block's `id::` value, or `null` when the block has none; `line` SHALL be the number of the block's first line in the page's source, counted from 1; `version` SHALL be the page version that `line` belongs to. The live view counts page versions itself, adding one for each change that any editor sharing the server makes to the page. The block names in a change event SHALL have the same form.

#### Scenario: A block with an id

- **WHEN** a plugin calls `host.block` on an element inside a block whose properties include `id:: 6512a0f4-0000-4000-8000-000000000001` and whose first line is line 7 of version 12
- **THEN** it receives `{ uuid: "6512a0f4-0000-4000-8000-000000000001", line: 7, version: 12 }`

#### Scenario: A block without an id

- **WHEN** a plugin calls `host.block` on an element inside a block with no `id::` whose first line is line 3 of version 12
- **THEN** it receives `{ uuid: null, line: 3, version: 12 }`

#### Scenario: Outside any block

- **WHEN** a plugin calls `host.block` on the page title
- **THEN** it receives `null`

### Requirement: Edits from a plugin

In the live web view, the host SHALL provide `host.edit({ block, content })`, which asks the editor to replace the named block's own text with `content`, and returns a promise. `content` SHALL be the block's text without its bullet or indentation, with its continuation lines and property lines and without its children. The host SHALL resolve a `uuid` to the block's current line, and the live view's server SHALL follow a name from an older version to the page's current version as the requirement "Block names follow later changes" says, settling the promise with `{ landed: false, reason: "stale" }` without sending an edit when the name can't be followed. The server SHALL then send a `workspace/applyEdit` request to the editor that made the page's latest version, naming that editor's buffer version, and settle the promise from that editor's next change to the page, following the edit's first line through that change's ranges: `{ landed: true, block }` with the block's new name when the block that starts there has the text `content`, and `{ landed: false, reason: "stale" }` when it does not. The promise SHALL settle with `{ landed: false, reason: "refused" }` when the editor refuses the request, and with `{ landed: false, reason: "timeout" }` when no change arrives within 2 seconds. The editor's `applied: true` answer alone SHALL NOT settle the promise. When no editor has the page open any more, the promise SHALL settle with `{ landed: false, reason: "stale" }`. The edit SHALL leave the buffer unsaved.

#### Scenario: An edit lands

- **WHEN** a plugin calls `host.edit` with the current name of a block and new content
- **THEN** the Neovim buffer holds the new content unsaved, the page redraws, and the promise settles with `landed: true` and the block's new name

#### Scenario: A name from an older version

- **WHEN** a plugin calls `host.edit` with a name that has no `uuid`, and the person has since typed in that block in Neovim
- **THEN** the promise settles with `landed: false` and reason `stale`, Neovim receives no request, and the typing stays

#### Scenario: A name from before another block's edit

- **WHEN** a plugin calls `host.edit` with a name that has no `uuid`, and since that name's version only a block above it has gained a line
- **THEN** the edit replaces the named block at its new line, one line lower, and the promise settles with `landed: true` and the block's name in the page's new version

#### Scenario: A block with an id moved

- **WHEN** a plugin holds the name of a block with an `id::`, the person adds two lines above the block, and the plugin calls `host.edit` with the old name
- **THEN** the edit replaces the block at its new line and the promise settles with `landed: true`

#### Scenario: Neovim drops the edit

- **WHEN** Neovim answers `applied: true` but its next change to the page does not hold the block with the new content
- **THEN** the promise settles with `landed: false` and reason `stale`

#### Scenario: No change arrives

- **WHEN** Neovim sends no change to the page within 2 seconds of the request
- **THEN** the promise settles with `landed: false` and reason `timeout`

### Requirement: Reading a block's text

In the live web view, the host SHALL provide `host.text(block)`, which returns a promise of the named block's own text as the editor's buffer holds it, unsaved changes included. The text SHALL be the block's text without its bullet or indentation, with its continuation lines and property lines and without its children: the text that `host.edit` replaces for that name. The host SHALL resolve a `uuid` to the block's current line and ask the live view's server for the block's text at that line and version. The server SHALL follow a name from an older version to the page's current version as the requirement "Block names follow later changes" says, and the host SHALL settle with `{ found: true, content, block }`, where `block` is `{ uuid: null, line, version }` for the line and version the server read, so that `host.edit` with it settles as `stale` after a later change to the block. The promise SHALL settle with `{ found: false, reason: "stale" }` without asking the server when a `uuid` names no block on the page, and SHALL settle with `stale` when the server can't follow the name, the line holds no block or no editor has the page open. It SHALL settle with `{ found: false, reason: "refused" }` when the server refuses the request or does not answer.

#### Scenario: Read, change part, write back

- **WHEN** a block of the page Fruit has the source `TODO Call [[Fruit]] about ((6512a0f4-0000-4000-8000-000000000002))` with a `priority:: high` property line, and a plugin reads it with `host.text`, replaces `TODO` with `DONE` and passes the result to `host.edit` with the name `host.text` returned
- **THEN** the edit lands and the Neovim buffer holds `DONE Call [[Fruit]] about ((6512a0f4-0000-4000-8000-000000000002))` with the `priority:: high` line, every other character unchanged

#### Scenario: Unsaved text

- **WHEN** the person types in a block in Neovim without saving, and a plugin then reads the block with its name from the change event
- **THEN** `content` holds the typed text, not the text in the file

#### Scenario: A name from an older version

- **WHEN** a plugin calls `host.text` with a name that has no `uuid` from version 12, and version 13 added a line to the block above it
- **THEN** the promise settles with `found: true`, the block's text and the name with the block's line in version 13 and the version 13

#### Scenario: A block with an id moved

- **WHEN** a plugin holds the name of a block with an `id::`, the person adds a line above the block, and the plugin calls `host.text` with the old name
- **THEN** the promise settles with `found: true`, the block's text and the name `{ uuid: null }` with the block's new line and the page's current version

#### Scenario: Typing between the read and the edit

- **WHEN** a plugin reads a block that has an `id::`, the person then types in that block, and the plugin calls `host.edit` with the name `host.text` returned
- **THEN** the promise settles with `landed: false` and reason `stale`, Neovim receives no request, and the typing stays

### Requirement: Inserting a block from a plugin

In the live web view, the host SHALL provide `host.insert({ block, content, sibling, before })`, which asks the editor to add a new block holding `content` next to or under the named block, and returns a promise. `content` SHALL have the form `host.edit` takes. The new block SHALL go where Logseq 0.10.15's `insertBlock` puts it ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L603-L646)), with `sibling` and `before` `false` when left out: after the named block and its children when `sibling` is true; right before the named block when both are true; as the named block's last child when neither is; and as its first child when only `before` is. A child SHALL take the indentation of the named block's existing children, or one tab more than the named block's when it has none, and the named block SHALL keep its text, its properties and its fold. The host SHALL name and send the edit, and settle `stale`, `refused` and `timeout`, as for `host.edit`. When the editor's next change to the page holds the new block, the promise SHALL settle with `{ landed: true, block }`, where `block` names the new block in the version that holds it, with `uuid` taken from an `id::` line in `content` or `null`. The edit SHALL leave the buffer unsaved.

#### Scenario: Add a last child

- **WHEN** a plugin calls `host.insert` with the name of a block that has one child and the content `Water the plants`, giving neither flag
- **THEN** the Neovim buffer holds `Water the plants` as the block's second child, unsaved, and the promise settles with `landed: true` and the new block's line and the page's new version

#### Scenario: Add a first child

- **WHEN** a plugin calls `host.insert` with `before: true` on a block that has children
- **THEN** the new block is the block's first child, at the indentation of the other children

#### Scenario: Add a child to a block without children

- **WHEN** a plugin calls `host.insert` with neither flag on a block indented with one tab that has no children
- **THEN** the new block follows the block's own lines, indented with two tabs

#### Scenario: Add the next sibling

- **WHEN** a plugin calls `host.insert` with `sibling: true` on a block that has children
- **THEN** the new block follows the block's last child, at the block's own indentation

#### Scenario: Add the previous sibling

- **WHEN** a plugin calls `host.insert` with `sibling: true` and `before: true`
- **THEN** the new block sits right before the named block, at its indentation

#### Scenario: Content with properties

- **WHEN** a plugin inserts the content `Call Ann` followed by the line `id:: 6512a0f4-0000-4000-8000-000000000003`
- **THEN** the new block's continuation line holds the property, and the name the promise returns has that `uuid`

#### Scenario: A name from an older version

- **WHEN** a plugin calls `host.insert` with a name that has no `uuid`, and the person has since changed that block's text in Neovim
- **THEN** the promise settles with `landed: false` and reason `stale`, and Neovim receives no request

### Requirement: Removing a block from a plugin

In the live web view, the host SHALL provide `host.remove({ block })`, which asks the editor to remove the named block with all its children, as Logseq 0.10.15's `removeBlock` does ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L668-L673)), and returns a promise. The host SHALL name and send the edit, and settle `stale`, `refused` and `timeout`, as for `host.edit`, except that the server SHALL NOT follow a name from an older version: such a name SHALL settle with `{ landed: false, reason: "stale" }` and Neovim SHALL receive no request, because the removal takes the block's children, which following doesn't protect. When the editor's next change to the page shows the removal, as the requirement "Confirming an edit that only removes lines" checks it, the promise SHALL settle with `{ landed: true }`. The edit SHALL leave the buffer unsaved.

#### Scenario: Remove a block with children

- **WHEN** a plugin calls `host.remove` with the name of a block that has two children, followed by another block
- **THEN** the Neovim buffer holds neither the block nor its children, unsaved, the following block is unchanged, and the promise settles with `landed: true`

#### Scenario: Remove the last block of a page

- **WHEN** a plugin removes the page's last block
- **THEN** the buffer ends with the block before it, and the promise settles with `landed: true`

#### Scenario: Neovim drops the removal

- **WHEN** Neovim answers `applied: true` but its next change to the page still holds the block
- **THEN** the promise settles with `landed: false` and reason `stale`

#### Scenario: A name from an older version

- **WHEN** a plugin holds a block's name without a `uuid`, the person then adds a child under that block in Neovim, and the plugin calls `host.remove` with the name
- **THEN** the promise settles with `landed: false` and reason `stale`, Neovim receives no request, and the child stays

### Requirement: Confirming an edit that only removes lines

In the live web view, when an edit to the page only removes lines and writes none, the host SHALL settle it as `landed` only when the editor's next change holds, where the removed lines began, the line that followed them, and, when the removal reached the end of the page, only when the line before them ends the page. An edit whose written text has no final newline SHALL likewise land only when that text ends the page. This SHALL apply to every such edit, whether a plugin or the browser's block editor made it.

#### Scenario: Backspace removes the first block

- **WHEN** the person presses Backspace in the page's emptied first block and Neovim applies the removal
- **THEN** the edit settles with `landed`

#### Scenario: A page without a final newline

- **WHEN** a plugin removes the last block of a page whose text has no final newline, and Neovim's next change leaves the block in place
- **THEN** the edit settles with `landed: false` and reason `stale`

#### Scenario: A dropped removal

- **WHEN** an edit removes a block and Neovim's next change to the page leaves that block in place
- **THEN** the edit settles with `landed: false` and reason `stale`

### Requirement: Live parts load only in the live view

The host SHALL load the code for page change delivery and edits from a separate module, which it imports only when the page metadata names that module under `live`, before it sets up plugins. A published page SHALL never request that module. In the live web view the host SHALL leave links and history to the browser, and the live view SHALL load the plugin host and the browser modules of the plugins that the garden's `:lsg/plugins` key turns on.

#### Scenario: Published page

- **WHEN** a reader opens a published page of a site with a plugin
- **THEN** the page requests no live module and the host stays within its size budget

#### Scenario: Live page

- **WHEN** the live web view serves a page with a plugin turned on
- **THEN** the host imports the live module once and `host.edit` is a function

### Requirement: A plugin's slash commands

In the live web view, the host SHALL provide `host.registerSlashCommand(label, callback)`, which adds a command named `label` to the block editor's `/` menu, as Logseq 0.10.15's `registerSlashCommand` does with a callback ([`LSPlugin.user.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L286-L299)), and returns a function that removes the command. The menu SHALL list the plugins' commands after `lsg`'s own, in the order they were registered among equal matches, and SHALL keep only those whose label matches the text typed after the `/`, ranked as `lsg` ranks its own `/` commands. Where `lsg` opens no `/` menu, such as after a `/` inside a URL or in the `<` menu, the plugins' commands SHALL stay out too. A label that is empty or not a string, or a callback that is not a function, SHALL register nothing and return a function that does nothing.

When the person picks a plugin's command, the editor SHALL remove the typed `/` and the text after it, as Logseq's `editor/clear-current-slash` step does, and save the block's text as leaving the editor does. Once the page shows the saved text, the editor SHALL open again on the saved block with the caret where the `/` was, and the host SHALL then call the callback once with `{ block }`, so the callback finds the editor open, as Logseq runs a plugin's `/` command while the person edits. When the text without the `/` is the block's saved text, the editor SHALL stay open without a save and the host SHALL call the callback at once. `block` SHALL be the name `host.block` gives the edited block in that version, as Logseq calls the callback with the edited block's uuid ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L499-L500)). When the save does not land, the host SHALL show the reason as the editor does for any save and SHALL NOT call the callback. An error the callback throws SHALL be logged under the plugin's id and SHALL leave the editor and other plugins working. The host SHALL remove a plugin's commands when the reader leaves the page, and when the plugin's `setup` throws. Logseq's other form, a list of editor steps in place of a callback, is out of this version: a non-function second argument registers nothing.

#### Scenario: The command joins the menu

- **WHEN** a plugin registers `Insert weather` and the person types `/wea` in the block editor
- **THEN** the menu lists `Insert weather` after any of `lsg`'s own commands that match `wea`

#### Scenario: Typed text filters the plugin's commands

- **WHEN** a plugin registers `Insert weather` and `Add checklist`, and the person types `/check`
- **THEN** the menu lists `Add checklist` and not `Insert weather`

#### Scenario: Only plugin commands match

- **WHEN** a plugin registers `Zzz plugin command` and the person types `/zzz`, which matches none of `lsg`'s own commands
- **THEN** the menu opens with `Zzz plugin command` alone

#### Scenario: Picking runs the callback with the block's name

- **WHEN** the person types `Call Ann /wea` in a block, picks the plugin's `Insert weather`, and the callback calls `host.edit` with the block it receives and the content `Call Ann sunny`
- **THEN** the callback runs once with a name from the version whose block reads `Call Ann ` without `/wea`, the edit lands, and the Neovim buffer holds `Call Ann sunny`, unsaved

#### Scenario: The editor stays open for the callback

- **WHEN** the person types `Call Ann /wea` in a block and picks the plugin's `Insert weather`, whose callback calls `host.getEditingBlockContent()`
- **THEN** the editor is open on the block with the caret after `Call Ann `, and the promise settles with `Call Ann `

#### Scenario: A command in a block with no other change

- **WHEN** the person opens a block that reads `Call Ann ` with a space at its end, types `/date` at its end and picks a plugin's command whose callback calls `host.insertAtEditingCursor('today')`
- **THEN** Neovim receives no edit, and the editor stays open and reads `Call Ann today`

#### Scenario: A callback that throws

- **WHEN** a plugin's callback throws
- **THEN** the host logs the error under the plugin's id, the block keeps its saved text, and the person can open the editor again

#### Scenario: A plugin whose setup fails

- **WHEN** a plugin's `setup` registers `Half done` and then throws, and the person types `/half`
- **THEN** the menu doesn't list `Half done`

#### Scenario: Removing a command

- **WHEN** a plugin calls the function `registerSlashCommand` returned and the person types `/wea`
- **THEN** the menu no longer lists `Insert weather`

#### Scenario: No menu in a URL

- **WHEN** a plugin registers a command and the person types `https://example.com/wea`
- **THEN** no menu opens

### Requirement: A block's properties from a plugin

In the live web view, the host SHALL provide `host.getBlockProperty(block, key)`, `host.upsertBlockProperty(block, key, value)` and `host.removeBlockProperty(block, key)`, as Logseq 0.10.15's plugin API does ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L784-L792)), each returning a promise. `block` SHALL be a block name, or a block's `uuid` as a string. Each call SHALL read the block's text as `host.text` does, and a call that changes the block SHALL write the new text as `host.edit` does, with the name `host.text` returned, so that it settles `landed`, `stale`, `refused` or `timeout` as `host.edit` does and never overwrites a change made after the read. The key SHALL match a property line's key regardless of letter case and with `_` read as `-`, as Logseq's parser reads keys ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L214-L216)), and SHALL be written in lower case. A key that is not a string, is empty, or holds a space or a colon SHALL make `getBlockProperty` settle with `null` and a change settle with `landed: false` and reason `refused`, without a request.

A block's properties SHALL be the lines of the form `key:: value` that follow its first line when that line is a title, and that start at its first line when that line is itself a property or opens a code fence, a quote or a table, as Logseq's `simplified-property?` and `insert-property` read them ([`property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L47-L51)).

- `getBlockProperty` SHALL settle with the property's value as the buffer holds it, trimmed, or with `null` when the block has no such property or cannot be read.
- `upsertBlockProperty` SHALL write `key:: value`, with `value` converted to text and trimmed. When the block has the property, its line SHALL take the new value in place. Otherwise the line SHALL go after the block's last property, or on the line after its first line when it has none, or as its first line when its text is empty, and before a `collapsed::` line, as Logseq's `set-block-property!` and its file writer order them ([`editor/property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor/property.cljs#L73-L140), [`file/core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L20-L30)). An `id::` line SHALL NOT be kept last. A `value` of `null` or `undefined` SHALL remove the property, as Logseq's `nil` does. A `value` that holds a line break SHALL settle with `landed: false` and reason `refused`, and nothing SHALL be sent.
- `removeBlockProperty` SHALL remove the property's line. When the block has no such property, it SHALL settle with `{ landed: true, block }` and send no edit.

Each change SHALL settle with `{ landed: true, block }` as `host.edit` does, and SHALL leave the buffer unsaved. The block's first line, its other properties and its other lines SHALL keep their text.

#### Scenario: Set a new property

- **WHEN** a plugin calls `host.upsertBlockProperty` with the name of the block `Water the plants`, whose only property is `id:: 6512a0f4-0000-4000-8000-000000000003`, the key `status` and the value `done`
- **THEN** the Neovim buffer holds the block with `id::` and then `status:: done` under its first line, unsaved, and the promise settles with `landed: true`

#### Scenario: Set a property on a block without properties

- **WHEN** a plugin sets `status` to `done` on a block whose text is two lines and has no properties
- **THEN** `status:: done` is the block's second line, and the old second line follows it

#### Scenario: Keep collapsed last

- **WHEN** a plugin sets a new property on a block with `collapsed:: true`
- **THEN** the new property's line sits right before `collapsed:: true`

#### Scenario: Change a property in place

- **WHEN** a plugin sets `status` to `done` on a block whose properties are `Status:: todo` and then `owner:: Ann`
- **THEN** the block's properties are `status:: done` and then `owner:: Ann`

#### Scenario: A block that opens a code fence

- **WHEN** a plugin sets `status` to `done` on a block whose first line opens a code fence
- **THEN** `status:: done` is the block's first line, and the code follows it unchanged

#### Scenario: Read a property

- **WHEN** a plugin calls `host.getBlockProperty` with the key `status` on a block with `status:: done`, and with the key `owner` on the same block
- **THEN** the first promise settles with `done` and the second with `null`

#### Scenario: Remove a property

- **WHEN** a plugin calls `host.removeBlockProperty` with the key `status` on a block with `status:: done` and `owner:: Ann`
- **THEN** the buffer holds the block with `owner:: Ann` and without the `status::` line, and the promise settles with `landed: true`

#### Scenario: Someone typed first

- **WHEN** the person types in the page after the host read the block and before the property's edit reaches Neovim
- **THEN** the promise settles with `landed: false` and reason `stale`, and the person's typing stays

#### Scenario: A value with a line break

- **WHEN** a plugin sets a property to a value that holds a line break
- **THEN** the promise settles with `landed: false` and reason `refused`, and Neovim receives no request

### Requirement: A plugin's commands in the command palette

In the live web view, the host SHALL provide `host.registerCommandPalette({ key, label, keybinding }, callback)`, which adds a command named `label` to the command palette, as Logseq 0.10.15's `registerCommandPalette` does ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L374-L389), [`plugin.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L289-L315)), and returns a function that removes the command. A `key` or `label` that is empty or not a string, or a callback that is not a function, SHALL register nothing and return a function that does nothing.

- The palette SHALL list a plugin's command with the view's own commands, under the id `plugin.<plugin id>/<key>`, in the same order and with the same filter as the view's commands. The palette SHALL list a command whose `keybinding.mode` is `editing` only in the block editor, one whose mode is `non-editing` only on a selection or on the page with neither, and any other command everywhere.
- Run from the block editor, the command SHALL save the block's text as leaving the editor does. Once the page shows the saved text, the editor SHALL open again on the saved block with the selection or caret where it was, and the host SHALL then call the callback once with `{ key, label, block, blocks }`, where `block` is the name `host.block` gives the edited block in that version and `blocks` is empty, so the callback finds the editor open, as Logseq's `invoke-command` runs a command without leaving the editor ([`command_palette.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/command_palette.cljs)). When the save changes nothing, the editor SHALL stay open and the host SHALL call the callback at once. When the save does not land, the host SHALL show the reason as the editor does for any save and SHALL NOT call the callback.
- Run on a selection, the host SHALL call the callback with `block` `null` and `blocks` holding the names of the selected blocks in page order, and the selection SHALL stay. Run on the page with neither, `block` SHALL be `null` and `blocks` empty.
- `keybinding.binding`, a key or a list of keys, or `keybinding.mac` on macOS, SHALL bind the command to each key, written with `mod` for Command on macOS and Control elsewhere, as Logseq writes keys. A bound key SHALL run the command where the palette would list it, and SHALL do nothing while the focus is in a text field other than the block editor. The palette SHALL show the command's key beside its name.
- The host SHALL leave a key unbound and log a warning under the plugin's id when the key is a sequence, has neither Mod nor Ctrl, has an arrow, Home, End, Page Up, Page Down, Backspace or Delete as its key, is a key the live view or the browser uses, or is a key an earlier palette command took, and SHALL still register the command without that key. A second command with the same `key` from one plugin SHALL register nothing and log a warning.
- A held key SHALL run the command once, and a key event with AltGr SHALL run nothing.
- An error the callback throws SHALL be logged under the plugin's id and SHALL leave the view and other plugins working. The host SHALL remove a plugin's commands when the reader leaves the page, and when the plugin's `setup` throws.

The commands decide no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Find a plugin's command in the palette

- **WHEN** a plugin registers `{ key: 'word-count', label: 'Count words' }` and the person presses `Mod+Shift+P` on the page and types `count`
- **THEN** the palette lists `Count words`

#### Scenario: Run from the block editor

- **WHEN** the person types `Call Ann` in a block, opens the palette, and runs a plugin command whose callback calls `host.edit` with the `block` it receives and the content `Call Ann today`
- **THEN** the callback runs once with a name from the version whose block reads `Call Ann`, the edit lands, the Neovim buffer holds `Call Ann today`, unsaved, and the editor is closed, since Neovim's change redrew the block

#### Scenario: The editor stays open for the callback

- **WHEN** the person types `Call Ann` in a block, moves the caret after `Call`, and runs a plugin command from the palette whose callback does nothing
- **THEN** the editor is open on the block with the caret after `Call`, the Neovim buffer holds `Call Ann`, unsaved, and the person can keep typing

#### Scenario: Run on the selection

- **WHEN** two blocks are selected and the person runs a plugin command from the palette
- **THEN** the callback receives `block` `null` and the two blocks' names in page order, and both blocks stay selected

#### Scenario: A key runs the command

- **WHEN** a plugin registers a command with `keybinding: { binding: 'mod+shift+e' }` and the person presses `Mod+Shift+E` in the block editor
- **THEN** the callback runs as it does from the palette, and the palette shows `Mod+Shift+E` beside the command

#### Scenario: A key the view uses stays with the view

- **WHEN** a plugin registers a command with `keybinding: { binding: 'mod+enter' }` and the person presses `Mod+Enter` in the block editor
- **THEN** the host logs a warning under the plugin's id, the task marker rotates as before, the callback doesn't run, and the palette lists the command with no key

#### Scenario: A key another plugin took

- **WHEN** two plugins each register a command with `mod+shift+e`
- **THEN** the first plugin's command has the key, and the host logs a warning for the second and lists it with no key

#### Scenario: A key that types

- **WHEN** a plugin registers a command with `keybinding: { binding: 'alt+e' }`
- **THEN** the host logs a warning, registers the command with no key, and `Alt+E` in the block editor types as before

#### Scenario: A command for editing only

- **WHEN** a plugin registers a command with `keybinding: { mode: 'editing', binding: 'mod+shift+e' }` and the person opens the palette with no block edited or selected
- **THEN** the palette doesn't list the command, and `Mod+Shift+E` doesn't run it

#### Scenario: A callback that throws

- **WHEN** a plugin command's callback throws
- **THEN** the host logs the error under the plugin's id, and the palette and the view's keys keep working

#### Scenario: Removing a command

- **WHEN** a plugin calls the function `registerCommandPalette` returned and the person opens the palette
- **THEN** the palette no longer lists the command, and its key does nothing

### Requirement: A plugin's key with no palette entry

In the live web view, the host SHALL provide `host.registerCommandShortcut(keybinding, callback, opts)`, which binds a key to the callback without listing a command in the command palette, as Logseq 0.10.15's `registerCommandShortcut` does ([`LSPlugin.user.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L164-L191), [`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L349-L382)), and returns a function that removes the key.

- `keybinding` SHALL be a key string, which the host SHALL read as `{ mode: 'global', binding }`, or an object with `mode`, `binding` and `mac`, which the host SHALL read as `host.registerCommandPalette` reads its `keybinding`: the same modes, `mod`, `mac` on macOS, a list of keys, the same keys left unbound with a warning, nothing while the focus is in a text field other than the block editor, one run for a held key, and no run with AltGr.
- The command's key SHALL be `opts.key`, or `$shortcut$` followed by the binding in snake case, such as `$shortcut$mod_shift_w` for `mod+shift+w`, as Logseq's `safeSnakeCase` writes it. A shortcut and a palette command with the same key from one plugin SHALL collide as two palette commands do: the later registers nothing and logs a warning.
- The command palette SHALL NOT list the command, and a bound key SHALL run it where the palette would list a palette command with that mode, calling the callback with `{ key, label, block, blocks }` as a palette command's key does, with `label` from `opts.label` or an empty string.
- A binding that is empty or missing, a callback that is not a function, or a binding whose every key the host leaves unbound SHALL register nothing and return a function that does nothing.
- An error the callback throws SHALL be logged under the plugin's id. The host SHALL remove a plugin's shortcuts when the reader leaves the page, and when the plugin's `setup` throws.

The shortcuts decide no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: A string key runs the callback

- **WHEN** a plugin calls `host.registerCommandShortcut('mod+shift+y', callback)` and the person presses `Mod+Shift+Y` on the page with no block edited or selected
- **THEN** the callback runs once with `key` `$shortcut$mod_shift_y`, `block` `null` and empty `blocks`

#### Scenario: The palette doesn't list the shortcut

- **WHEN** a plugin registers a shortcut with `opts.label` `Insert weather` and the person opens the palette and types `weather`
- **THEN** the palette lists no `Insert weather` command

#### Scenario: A shortcut for editing only

- **WHEN** a plugin registers `{ mode: 'editing', binding: 'mod+shift+u' }` and the person presses `Mod+Shift+U` in the block editor, then on the page with no block edited
- **THEN** the callback runs from the block editor with the edited block's name, and the key on the page does nothing

#### Scenario: A key the view uses

- **WHEN** a plugin calls `host.registerCommandShortcut('mod+enter', callback)`, or `host.registerCommandShortcut('mod+shift+w', callback)` as Logseq's weather example does
- **THEN** the host logs a warning under the plugin's id and registers nothing; `Mod+Enter` in the block editor rotates the task marker as before, and `Mod+Shift+W` stays the browser's key that closes the window

#### Scenario: Removing the shortcut

- **WHEN** a plugin calls the function `registerCommandShortcut` returned and the person presses the key
- **THEN** the callback doesn't run

### Requirement: A plugin's block menu items

In the live web view, the host SHALL provide `host.registerBlockContextMenuItem(label, callback)`, which adds an item named `label` to the block menu a right-click on a bullet opens, as Logseq 0.10.15's `registerBlockContextMenuItem` does ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L587)), and returns a function that removes the item. The block menu SHALL list the plugins' items after its own last item, Collapse all, in the order they were registered, as Logseq's `block-context-menu-content` draws them ([`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L274-L281)). The selection menu SHALL NOT list them, as Logseq's doesn't. A label that is empty or not a string, or a callback that is not a function, SHALL register nothing and return a function that does nothing.

When the person chooses a plugin's item, the menu SHALL close and the host SHALL call the callback once with `{ block }`, where `block` is the name `host.block` gives the right-clicked block, in place of the `uuid` Logseq passes. An error the callback throws, or a promise it returns that rejects, SHALL be logged under the plugin's id and SHALL leave the menu and other plugins working. The host SHALL remove a plugin's items when the reader leaves the page, and when the plugin's `setup` throws.

#### Scenario: The item joins the block menu

- **WHEN** a plugin registers `Mark reviewed` and the person right-clicks a block's bullet
- **THEN** the block menu lists `Mark reviewed` after Collapse all

#### Scenario: Choosing runs the callback with the block's name

- **WHEN** the person right-clicks the bullet of `second`, chooses `Mark reviewed`, and the callback calls `host.upsertBlockProperty` with the block it receives, `reviewed` and `true`
- **THEN** the callback runs once with the name of `second`, and the Neovim buffer holds `reviewed:: true` under `second`, unsaved

#### Scenario: The selection menu has no plugin items

- **WHEN** two blocks are selected and the person right-clicks the selection
- **THEN** the selection menu doesn't list `Mark reviewed`

#### Scenario: A callback that throws

- **WHEN** a plugin's item callback throws
- **THEN** the host logs the error under the plugin's id, and the person can open the block menu again and choose another item

#### Scenario: Removing an item

- **WHEN** a plugin calls the function `registerBlockContextMenuItem` returned and the person right-clicks a bullet
- **THEN** the block menu no longer lists the item

#### Scenario: A plugin whose setup fails

- **WHEN** a plugin's `setup` registers `Half done` and then throws, and the person right-clicks a bullet
- **THEN** the block menu doesn't list `Half done`

#### Scenario: An item without a callback

- **WHEN** a plugin calls `registerBlockContextMenuItem` with an empty label, or with a label and no function
- **THEN** no item is added and the call returns a function that does nothing

### Requirement: A plugin's page menu items

In the live web view, the host SHALL provide `host.registerPageMenuItem(label, callback)`, which adds an item named `label` to the page items in More, as Logseq 0.10.15's `registerPageMenuItem` adds one to the page menu ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L492-L495)), and returns a function that removes the item. More SHALL list the plugins' items right after Make public or Make private, its last page item, in the order they were registered, as Logseq's `page-menu` lists them after its own items ([`page_menu.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L162-L166)). The plugins' items SHALL show exactly when More's page items show, so they are absent while the view is zoomed into a block. A label that is empty or not a string, or a callback that is not a function, SHALL register nothing and return a function that does nothing.

When the person chooses a plugin's item, More SHALL close and the host SHALL call the callback once with `{ page }`, where `page` is the title of the page the view shows in lower case, as Logseq passes the page's name. An error the callback throws, or a promise it returns that rejects, SHALL be logged under the plugin's id and SHALL leave More and other plugins working. The host SHALL remove a plugin's items when the reader leaves the page, and when the plugin's `setup` throws.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply: the items act on the page the view already shows.

#### Scenario: The item joins the page items

- **WHEN** a plugin registers `Count words` and the person opens More on `Fruit`
- **THEN** More lists `Count words` right after Make public

#### Scenario: Choosing runs the callback with the page's name

- **WHEN** the person chooses `Count words` on `Fruit`, and the callback reads the page with `host.getPage` and sets a property on its first block with `host.upsertBlockProperty`
- **THEN** More closes, the callback runs once with `{ page: 'fruit' }`, `host.getPage` answers with the page `Fruit`, and the Neovim buffer holds the property, unsaved

#### Scenario: No plugin items while zoomed

- **WHEN** the view is zoomed into a block of `Fruit` and the person opens More
- **THEN** More doesn't list `Count words`

#### Scenario: A callback that throws

- **WHEN** a plugin's page menu item callback throws
- **THEN** the host logs the error under the plugin's id, and the person can open More again and choose another item

#### Scenario: Removing an item

- **WHEN** a plugin calls the function `registerPageMenuItem` returned and the person opens More
- **THEN** More no longer lists the item

#### Scenario: A plugin whose setup fails

- **WHEN** a plugin's `setup` registers `Half done` with `registerPageMenuItem` and then throws, and the person opens More
- **THEN** More doesn't list `Half done`

#### Scenario: An item without a callback

- **WHEN** a plugin calls `registerPageMenuItem` with an empty label, or with a label and no function
- **THEN** no item is added and the call returns a function that does nothing

### Requirement: Renderer slots follow the open page

In the live web view, after a change from the editor, the host SHALL call each `onMacroRendererSlotted` listener once for each slot whose nearest block with a line is a block the change reports as `changed` or `added`, with a signal that aborts when that block's change-event signal aborts, before it calls `onPageChanged` listeners. When the change replaced all of `<main>`, the host SHALL call the listener once for every slot in `<main>`, and a slot outside every block SHALL get a signal that aborts at the next such replacement. When the host calls a version 1 plugin's `onPageAdopted` listeners again after a change, it SHALL NOT call that plugin's slot listeners a second time for the same slot. A slot filled when the listener registered SHALL get a signal that aborts when its block changes again or is removed, or when the plugin's page signal aborts. A click or a Shift-click inside a slot SHALL neither open the block editor nor select the block, as Logseq 0.10.15 stops a slot's `mousedown` from reaching its block ([`plugins.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins.cljs#L975-L1000)).

#### Scenario: The slot's block changes

- **WHEN** a plugin drew into the slot of `- {{renderer :kanban, todo}}` and the person changes that block to `- {{renderer :kanban, done}}` in Neovim
- **THEN** the listener runs once with the new slot and `arguments` `[":kanban", "done"]`, and the signal of the first call is aborted

#### Scenario: Another block changes

- **WHEN** a plugin holds a slot's signal and the person changes a different block that holds no slot
- **THEN** the listener does not run and the held signal stays unaborted

#### Scenario: The slot's block is removed

- **WHEN** the person deletes the block that holds a slot
- **THEN** the signal of the slot's last call is aborted

#### Scenario: A version 1 plugin is active

- **WHEN** a plugin that only listens for adoption is active, so each change replaces `<main>`, and the person changes a block
- **THEN** each slot listener runs exactly once for each slot in the new `<main>`

#### Scenario: A click inside a plugin's view

- **WHEN** a plugin drew a clickable element, such as a list item with a click handler, into a slot and the person clicks it
- **THEN** the element's own handler runs and the block editor stays closed

### Requirement: Reading another page

In the live web view, the host SHALL provide `host.getPage(name)`, which returns a promise of the page Logseq 0.10.15's `logseq.Editor.getPage` returns for a string name, or `null`. Logseq finds the page entity whose `:block/name` is the name in lower case ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L542-L548), [model.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1040-L1044)); `lsg` SHALL find a page for every name that the [Logical Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md) rule says exists, with letter case ignored. The page SHALL be `{ name, originalName, "journal?", journalDay, properties, alias, file }`: `name` in lower case, `originalName` as the page's title or first reference spells it, `journalDay` as the number `yyyymmdd` for a journal and `null` otherwise, `properties` as the page's property keys in camel case with their values as text, `alias` as a list of `{ name }`, and `file` as `{ path }` relative to the garden, or `null` when the page has no file. The answer SHALL come from `lsg lsp`'s index, with a page's unsaved Neovim text in place of its file's. A name that is an alias of a page SHALL return the alias's own page, with no file and with `alias` naming the source page and the source's other aliases, as Logseq's graph parser writes the alias page ([extract.cljc](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L65-L94)). Today's journal SHALL be found with no file and no link, as Logseq creates it when it starts. A name that is not a string, a name that parses as a uuid, a name with a space at either end, which Logseq keeps in the name, and a name Logseq would not know SHALL return `null`. When the server refuses the request or does not answer, the promise SHALL settle with `null`.

#### Scenario: A page with a file

- **WHEN** a plugin calls `host.getPage("project alpha")` and the garden has `pages/Project Alpha.md` with the page property `status:: active`
- **THEN** the promise settles with `name: "project alpha"`, `originalName: "Project Alpha"`, `"journal?": false`, `properties: { status: "active" }` and `file: { path: "pages/Project Alpha.md" }`

#### Scenario: A page that only links name

- **WHEN** a block writes `[[Someday]]`, no file has that title, and a plugin calls `host.getPage("Someday")`
- **THEN** the promise settles with `name: "someday"`, `originalName: "Someday"` and `file: null`

#### Scenario: A page that only tags name

- **WHEN** a block writes `#reading`, no file has that title, and a plugin calls `host.getPage("reading")`
- **THEN** the promise settles with `name: "reading"` and `file: null`

#### Scenario: A page that only a property value names

- **WHEN** a block writes `type:: [[Book]]`, no file has that title, and a plugin calls `host.getPage("book")`
- **THEN** the promise settles with `name: "book"` and `file: null`

#### Scenario: An alias

- **WHEN** `pages/Project Alpha.md` starts with `alias:: PA` and a plugin calls `host.getPage("pa")`
- **THEN** the promise settles with `name: "pa"`, `originalName: "PA"`, `file: null` and `alias: [{ name: "project alpha" }]`

#### Scenario: A namespace parent with no file

- **WHEN** the garden has `pages/Project___Alpha.md`, no file has the title `Project`, and a plugin calls `host.getPage("project")`
- **THEN** the promise settles with `name: "project"` and `file: null`

#### Scenario: A journal with a file and one without

- **WHEN** the garden has `journals/2026_12_31.md`, a block links `[[Jan 2nd, 2027]]`, no file holds that journal, and a plugin calls `host.getPage` with each journal's title in the garden's date format
- **THEN** the first settles with `"journal?": true`, `journalDay: 20261231` and the journal's file, and the second with `"journal?": true`, `journalDay: 20270102` and `file: null`

#### Scenario: A journal's date spelled another way

- **WHEN** the garden titles journals `yyyy-MM-dd EEE` and a plugin calls `host.getPage("Dec 31st, 2026")` and `host.getPage("2026-12-31 Thu")`
- **THEN** the first settles with `null`, since Logseq names the journal only by its title, and the second with the journal of `journals/2026_12_31.md`

#### Scenario: A name in a different letter case

- **WHEN** a plugin calls `host.getPage("PROJECT ALPHA")`
- **THEN** the promise settles with the page of `pages/Project Alpha.md`, with `originalName: "Project Alpha"`

#### Scenario: A hidden page

- **WHEN** `pages/Private.md` has `public:: false`, `logseq/config.edn` hides the folder `pages/drafts` with `:hidden`, and a plugin asks for `Private` and for the title of a page in `pages/drafts`
- **THEN** the first settles with the page of `pages/Private.md`, as Logseq's editor shows a page that publishing leaves out, and the second with `null`, since Logseq leaves a hidden folder out of the graph

#### Scenario: Property key pages and built-in pages

- **WHEN** a block writes `status:: done`, no file has the title `status` or `TODO`, and a plugin calls `host.getPage("status")` and `host.getPage("todo")`
- **THEN** each promise settles with a page with `file: null`

#### Scenario: Today's journal

- **WHEN** no file holds today's journal and no block links it, and a plugin calls `host.getPage` with today's journal title
- **THEN** the promise settles with `"journal?": true` and `file: null`

#### Scenario: A name Logseq does not know

- **WHEN** a plugin calls `host.getPage` with a name no page, link, tag, property, alias or namespace in the garden uses, or with a uuid
- **THEN** the promise settles with `null`

#### Scenario: Unsaved text

- **WHEN** the person adds `status:: paused` to the properties of `Project Alpha` in Neovim without saving, and a plugin calls `host.getPage("Project Alpha")`
- **THEN** `properties.status` is `"paused"`

### Requirement: Reading another page's blocks

In the live web view, the host SHALL provide `host.getPageBlocksTree(name)`, which returns a promise of the blocks of the page `host.getPage(name)` finds, as a tree, as Logseq 0.10.15's `logseq.Editor.getPageBlocksTree` does ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L770-L776)), or `null` when `host.getPage` would return `null` or the server refuses or does not answer. A page with no file, an alias's page included, SHALL have an empty list. The blocks SHALL come from the page's text, with unsaved Neovim text in place of its file's: each bullet starts a block, a `- ` line inside a code fence starts none, and a block's children are the blocks indented under it. Text before the first bullet SHALL form a first block with `"preBlock?": true`. Each block SHALL be `{ content, properties, uuid, children, block }`: `content` is the block's own text as `host.text` returns it; `properties` holds its property keys in camel case with their values as text; `uuid` is the value of its `id::` in lower case, or `null`; and `block` is a block name. On the page the live view shows, while an editor has that page open, the name of each bulleted block SHALL be `{ uuid, line, version }` with the block's first line and the page's version, which `host.text` and `host.edit` accept. On another page, and for the block before the first bullet, it SHALL be `{ uuid, line: null, version: null }`.

#### Scenario: A page's open tasks

- **WHEN** `pages/Project Alpha.md` holds `- Tasks` with the children `- TODO Write the plan` and `- DONE Pick a name`, and a plugin calls `host.getPageBlocksTree("project alpha")` from another page
- **THEN** the promise settles with one block whose `content` is `Tasks` and whose `children` hold two blocks with the `content` `TODO Write the plan` and `DONE Pick a name`, each with `block.line` `null`

#### Scenario: Page properties and block properties

- **WHEN** the page starts with `status:: active` before its first bullet, and a block has the property line `due-date:: [[Jan 2nd, 2027]]` and `id:: 6512A0F4-0000-4000-8000-000000000009`
- **THEN** the first block has `"preBlock?": true` and `properties: { status: "active" }`, and the other block has `properties` with `dueDate: "[[Jan 2nd, 2027]]"` and `uuid: "6512a0f4-0000-4000-8000-000000000009"`

#### Scenario: The open page's blocks can be edited

- **WHEN** a plugin on the page Fruit calls `host.getPageBlocksTree("Fruit")`, then passes a block's `block` to `host.edit` with new text
- **THEN** each block's name carries its line and the page's version, and the edit lands in the Neovim buffer

#### Scenario: A page with no file

- **WHEN** a plugin calls `host.getPageBlocksTree` with the name of a page that only links name, or with an alias
- **THEN** the promise settles with an empty list

#### Scenario: A name Logseq does not know

- **WHEN** a plugin calls `host.getPageBlocksTree` with a name `host.getPage` answers `null` for
- **THEN** the promise settles with `null`

### Requirement: Block names follow later changes

The live view's server SHALL keep, for each page, which lines each change to its recent versions touched, found by comparing the page's text before and after the change line by line, and SHALL follow a block name from an older version to the page's current version through them, so that a name stays usable as a Logseq block's uuid does ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L603-L673)). The name's line SHALL move by the lines each change adds or removes above the block. The server SHALL answer `stale` when a change since the name's version touched the block's own lines, including text added to its end, and when it no longer holds every change since that version: after a change that replaces the whole buffer, after another editor draws the page, after the page was closed and opened again, or once more versions have passed than it keeps. It SHALL also answer `stale` when the followed line no longer starts a block, as when a code fence opened above takes it in. A block removed since the name's version SHALL leave its name stale, even when another block has the same text. Children added, changed or removed under the block SHALL leave its name usable. A change that touches the block on the line above the named block SHALL leave the named block's name usable.

Block names decide no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Change two selected blocks from one command

- **WHEN** two blocks without an `id::` are selected and a plugin's palette command calls `host.upsertBlockProperty(block, 'type', 'book')` for each name in `blocks`, awaiting each call
- **THEN** both calls settle with `landed: true`, and the Neovim buffer holds `type:: book` under each block's first line, unsaved

#### Scenario: Typing elsewhere on the page

- **WHEN** a plugin holds a name without a `uuid`, the person types in another block below it in Neovim, and the plugin calls `host.edit` with the name
- **THEN** the edit lands on the named block

#### Scenario: A child added under the block

- **WHEN** a plugin holds a name without a `uuid`, another call adds a child under that block, and the plugin then calls `host.edit` with the name
- **THEN** the edit replaces the block's own text and keeps the child

#### Scenario: Another editor drew the page

- **WHEN** a plugin holds a name without a `uuid` and another editor sharing the server opens the page and draws it
- **THEN** `host.edit` with the name settles with `landed: false` and reason `stale`

### Requirement: The current page and blocks

In the live web view, the host SHALL provide `host.currentPage()`, `host.currentBlock()` and `host.selectedBlocks()`, each returning a promise, as Logseq 0.10.15's `logseq.Editor.getCurrentPage`, `getCurrentBlock` and `getSelectedBlocks` do ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L528-L540), [api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L704-L712)). Each block in an answer SHALL be the name `host.block` returns for that block's element.

- `host.currentPage()` SHALL settle with the block name of the zoomed block when the view is zoomed into a block, as Logseq routes a zoom to the block's uuid. Otherwise it SHALL settle with what `host.getPage` settles with for the shown page's lower-case name, and with `null` on a view that shows no page. Which pages exist follows `Reading another page`, so the page cases of the parity rule apply there, not here.
- `host.currentBlock()` SHALL settle with the name of the block whose editor is open, or, when no editor is open, of the first selected block, as Logseq does; otherwise with `null`.
- `host.selectedBlocks()` SHALL settle with the names of the selected blocks in page order, or with `null` when no block is selected.

#### Scenario: The page shown

- **WHEN** the live view shows `pages/Project Alpha.md`, not zoomed, and a plugin calls `host.currentPage()`
- **THEN** the promise settles with the page `host.getPage("project alpha")` gives, with `name: "project alpha"`

#### Scenario: A zoomed view

- **WHEN** the view is zoomed into a block whose first line is line 5 of version 8 and a plugin calls `host.currentPage()`
- **THEN** the promise settles with `{ uuid: null, line: 5, version: 8 }`

#### Scenario: The block being edited

- **WHEN** a person edits the block whose first line is line 3 of version 8 and a plugin's palette command calls `host.currentBlock()`
- **THEN** the promise settles with `{ uuid: null, line: 3, version: 8 }`, and `host.text` with that name reads the block's saved text

#### Scenario: No editor open, blocks selected

- **WHEN** no editor is open, the blocks on lines 3 and 7 are selected, and a plugin calls `host.currentBlock()`
- **THEN** the promise settles with the name of the block on line 3

#### Scenario: Nothing edited or selected

- **WHEN** no editor is open, no block is selected, and a plugin calls `host.currentBlock()` and `host.selectedBlocks()`
- **THEN** both promises settle with `null`

#### Scenario: The selected blocks

- **WHEN** a person selects the blocks on lines 7 and 3 with Shift+Up and a plugin calls `host.selectedBlocks()`
- **THEN** the promise settles with the names of the block on line 3 and the block on line 7, in that order

### Requirement: Plugin settings

In the live web view, the host SHALL give each plugin `host.useSettingsSchema(schema)`, `host.settings`, `host.updateSettings(attrs)` and `host.onSettingsChanged(listener)`, as Logseq 0.10.15's `logseq.useSettingsSchema`, `logseq.settings`, `logseq.updateSettings` and `logseq.onSettingsChanged` work ([LSPlugin.user.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L611-L632), [LSPlugin.core.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.core.ts#L70-L135)). A published site SHALL have none of them.

- A plugin's settings SHALL live in `~/.logseq/settings/<plugin id>.json`, the file Logseq 0.10.15 uses ([plugin.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/electron/electron/plugin.cljs#L260-L261)), where the id is the manifest's `id`.
- The host SHALL read the file before it calls the plugin's `setup`, so `host.settings` holds the file's object during `setup`. A missing file SHALL read as `{}`, and reading SHALL NOT create it.
- `host.useSettingsSchema(schema)` SHALL make `host.settings` hold each schema item's `default` under its `key` wherever the file lacks the key, as Logseq's `mergeSettingsWithSchema` does, SHALL write those defaults into the file, as Logseq saves its settings after the merge, and SHALL return the host.
- `host.updateSettings(attrs)` SHALL merge `attrs` into the file's object, merging nested objects and replacing arrays and other values, as Logseq's `deepMerge` does, write the file as JSON indented by two spaces, as Logseq does, and return a promise that settles with `{ saved: true }`, or with `{ saved: false, reason }` when it wrote nothing.
- `host.onSettingsChanged(listener)` SHALL call `listener(settings, previous)` whenever `host.settings` changes, whether from `updateSettings` or from any program that changes the file, and SHALL return a function that removes the listener.
- `lsg lsp` SHALL read and write the file only for a plugin id that `:lsg/live-plugins` lists, and only for a request with the live view's token. A plugin that `:lsg/plugins` turns on SHALL read `{}` and SHALL NOT write.
- When the file is a symbolic link, `lsg lsp` SHALL write the file it links to and keep the link.

Settings name no page, so the page cases of the Logseq parity rule don't apply.

#### Scenario: Settings read before setup

- **WHEN** `~/.logseq/settings/kanban.json` holds `{"tag": "board"}` and the plugin `kanban` reads `host.settings.tag` in `setup`
- **THEN** it reads `"board"`

#### Scenario: A schema's defaults fill missing keys

- **WHEN** the file holds `{"tag": "board"}` and the plugin calls `host.useSettingsSchema([{ key: "tag", default: "kanban" }, { key: "columns", default: 3 }])`
- **THEN** `host.settings` holds `tag: "board"` and `columns: 3`, and the file holds both keys

#### Scenario: No file yet

- **WHEN** `~/.logseq/settings/kanban.json` does not exist and the plugin reads `host.settings`
- **THEN** it reads `{}`, and the file still does not exist

#### Scenario: Update merges into the file

- **WHEN** the file holds `{"tag": "board", "colors": {"done": "green"}, "lanes": ["a", "b"]}` and the plugin calls `host.updateSettings({ colors: { todo: "red" }, lanes: ["c"] })`
- **THEN** the file holds `tag: "board"`, `colors` with `done: "green"` and `todo: "red"`, and `lanes: ["c"]`, indented by two spaces, the promise settles with `{ saved: true }`, and each `onSettingsChanged` listener gets the new settings and the previous ones

#### Scenario: A change made in another program

- **WHEN** a person saves `{"tag": "projects"}` to the file in a text editor while the live view shows a page
- **THEN** the plugin's `onSettingsChanged` listener runs with `tag: "projects"`, and `host.settings.tag` reads `"projects"`

#### Scenario: A file that holds no JSON object

- **WHEN** the file holds text that is not a JSON object and the plugin calls `host.updateSettings({ tag: "x" })`
- **THEN** the file keeps its text, and the promise settles with `{ saved: false, reason: "unreadable" }`

#### Scenario: A plugin the garden doesn't list

- **WHEN** a request asks `lsg lsp` to read or write the settings of an id that no manifest in `:lsg/live-plugins` has
- **THEN** `lsg lsp` answers a read with no settings for that id, refuses a write, and reads and writes no file

#### Scenario: A request without the token

- **WHEN** a request for settings comes without the live view's token
- **THEN** `lsg lsp` refuses it

#### Scenario: A linked settings file

- **WHEN** `~/.logseq/settings/kanban.json` is a symbolic link into another folder and the plugin calls `host.updateSettings({ tag: "x" })`
- **THEN** the file the link names holds the new settings, and the link stays

#### Scenario: A published site

- **WHEN** a plugin runs on a site `lsg publish` built
- **THEN** its host has no `settings`, `useSettingsSchema`, `updateSettings` or `onSettingsChanged`

### Requirement: A plugin's settings form

In the live web view, a person SHALL be able to change a plugin's settings in a form drawn from the schema the plugin gave `host.useSettingsSchema`, as Logseq 0.10.15's plugin settings panel does ([`plugins_settings.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins_settings.cljs#L28-L141)). The form SHALL be a dialog named `Settings: <plugin id>`, SHALL name the plugin's settings file, `~/.logseq/settings/<plugin id>.json`, and SHALL draw one row for each schema item, in the schema's order:

- each row but a heading SHALL start with the item's `key` and `title`, followed by its `description`;
- a `string` or `number` item SHALL get an input of the type `inputAs` names, such as `color`, `date` or `range`, a text box when `inputAs` is missing, or a text area when `inputAs` is `textarea`, holding the item's value or its `default`;
- a `boolean` item SHALL get a switch, checked when the value is `true`, or when the value is not a boolean and the `default` is truthy;
- an `enum` item SHALL get a list of its `enumChoices`, or radio buttons when `enumPicker` is `radio`, or checkboxes when `enumPicker` is `checkbox`, with the value's choice or choices chosen;
- an `object` item SHALL show its value as JSON indented by two spaces, and the settings file's place;
- a `heading` item SHALL show its `title` as a heading and its `description`, with no value;
- an item of any other type SHALL show `#Not Handled#<key>`, and a plugin with no schema items SHALL show `No Settings Schema!`.

Each change SHALL save its key as `host.updateSettings({ [key]: value })` does, so the file, `host.settings`, `onSettingsChanged` listeners and other tabs see it: a switch saves `true` or `false`, a list or radio button the chosen text, checkboxes the list of checked choices in the order of `enumChoices`, and an input the text it holds, one second after the last change, as Logseq saves it. Closing the form SHALL send any save still waiting. When a save settles with `{ saved: false }`, the view SHALL show an error notice that names the key and the file. While the form is open, a change to the plugin's settings from anywhere else SHALL show in each row except an input the person is typing in.

The command palette SHALL list `Settings: <plugin id>` for each plugin whose schema has an item, and running it SHALL open the form. `host.showSettingsUI()` SHALL open the plugin's form, and `host.hideSettingsUI()` SHALL close the form when it shows the plugin's settings, as Logseq's calls do ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L1059-L1061)). Escape SHALL close the form, Tab SHALL keep the focus inside it, and the page's keys SHALL wait while it has the focus. A published site SHALL have neither call.

Each `description` SHALL be drawn as Markdown, as Logseq turns it into HTML with `marked` and cleans it with DOMPurify ([`plugin.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L42-L48), [`plugins_settings.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins_settings.cljs#L9-L19)): paragraphs, headings, lists, quotes, code blocks, rules, inline code, bold, italics, strikethrough, links, images, autolinks, hard line breaks and the description's own inline HTML SHALL draw as formatted elements, and other Markdown SHALL show as its text. The drawn description SHALL hold only elements that show text, links, images, lists, quotes, code and tables, and no script, style, form, frame, event handler attribute or `style` attribute. A link or image address SHALL be `http:`, `https:`, `mailto:` or relative, and any other address SHALL be left off. A link SHALL open in a new tab. A description that is not a string SHALL be drawn as the string JavaScript makes of it.

Settings name no page, so the page cases of the Logseq parity rule don't apply.

#### Scenario: The palette opens the form

- **WHEN** the plugin `kanban` called `host.useSettingsSchema` with an item, and the person runs `Settings: kanban` from the command palette
- **THEN** the form for `kanban` opens with a row for each schema item, and the focus is in its first input

#### Scenario: Each kind of item draws as Logseq's panel draws it

- **WHEN** the schema holds a `string` item `tag` titled `Tag`, a `number` item, a `heading`, a `boolean`, an `enum` with no `enumPicker`, an `enum` with `enumPicker` `checkbox`, an `object`, a `string` with `inputAs` `textarea` and an item of the type `date-range`
- **THEN** the form shows `tag › Tag` over a text box, a number input, a heading, a switch, a list, checkboxes, the object's JSON with the file's place, a text area and `#Not Handled#<key>`, each holding the setting's value or its default

#### Scenario: A description draws its Markdown

- **WHEN** the `tag` item's description is ``The tag of a **board**. See [boards](https://example.com/boards).``
- **THEN** the row shows `board` in bold and `boards` as a link to `https://example.com/boards` that opens in a new tab

#### Scenario: A description can't run code

- **WHEN** an item's description holds ``Edit `colors` by hand.``, a `<script>` element and an `<img>` with a `javascript:` address and an `onerror` attribute
- **THEN** the row shows `colors` as code, holds no script, no `onerror` attribute and no `javascript:` address, and neither script runs

#### Scenario: A change saves its key

- **WHEN** the person types `projects` in the `tag` box, types `5` in a `number` box, turns on a switch, picks `dark` in a list and checks `done` among checkboxes that had `todo` checked
- **THEN** the file holds `tag: "projects"` a second after the typing stops, `"5"` as text, `true`, `"dark"` and `["todo", "done"]`, and every other key stays

#### Scenario: A change made elsewhere shows in the form

- **WHEN** the form is open and another program saves the file with the switch's key `false`
- **THEN** the switch turns off

#### Scenario: A save that fails

- **WHEN** the file holds text that is not a JSON object and the person turns on a switch
- **THEN** an error notice names the key and the file, and the file keeps its text

#### Scenario: The plugin opens and closes the form

- **WHEN** the plugin calls `host.showSettingsUI()` and then `host.hideSettingsUI()`
- **THEN** the form opens and then closes

#### Scenario: A published site

- **WHEN** a plugin runs on a site `lsg publish` built
- **THEN** its host has no `showSettingsUI` or `hideSettingsUI`

### Requirement: A plugin's messages

In the live web view, the host SHALL provide `host.showMsg(content, status, options)` and `host.closeMsg(key)`, as Logseq 0.10.15's `logseq.UI.showMsg` and `closeMsg` ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L883-L890), [`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/sdk/ui.cljs#L17-L36)). `showMsg` SHALL show `content` in a notice of the live view's notice stack, styled by `status`: `success` when `status` is missing, or `warning`, `error`, or any other string, which draws as information. `options` MAY hold `key`, a string, and `timeout`, a number of milliseconds. The notice SHALL close itself as Logseq's `notification/show!` closes one ([`notification.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/notification.cljs#L17-L39)): after `timeout` milliseconds when `timeout` is a positive number, never when `timeout` is `0`, and with no timeout after 2 seconds, except that an `error` notice with no timeout stays until the person closes it. A call whose `key` names a notice on screen SHALL replace that notice's content and status in place and start its timeout again. `showMsg` SHALL answer with a promise of the notice's key: `key` when the call gave one, and otherwise a new key no other notice has. `closeMsg(key)` SHALL close the notice with that key, and SHALL do nothing for a key no notice has or a key that is not a string.

Content that is not a string SHALL be drawn as the string JavaScript makes of it, and no content SHALL ever be drawn as HTML. Content that starts with `[:`, which Logseq reads as Hiccup and draws as HTML, SHALL show as its text.

The host SHALL NOT close a plugin's notices when the plugin's `setup` throws, as Logseq leaves a plugin's notifications on screen.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply: a message names no page.

#### Scenario: A success message closes itself

- **WHEN** a plugin calls `host.showMsg('Copied 3 blocks')`
- **THEN** a success notice with the text `Copied 3 blocks` shows at the top right, the call answers with a key, and the notice closes after 2 seconds

#### Scenario: An error stays until closed

- **WHEN** a plugin calls `host.showMsg('No tasks found', 'error')`
- **THEN** an error notice with the role `alert` shows and is still there after 3 seconds, and the person's click on its close button removes it

#### Scenario: A timeout of 0 keeps the notice

- **WHEN** a plugin calls `host.showMsg('Syncing', 'warning', { timeout: 0 })`
- **THEN** the warning notice is still there after 3 seconds

#### Scenario: A key replaces and closes a notice

- **WHEN** a plugin calls `host.showMsg('Syncing 1 of 3', 'success', { key: 'sync', timeout: 0 })`, then `host.showMsg('Syncing 2 of 3', 'success', { key: 'sync', timeout: 0 })`, and then `host.closeMsg('sync')`
- **THEN** both calls answer `sync`, one notice shows `Syncing 2 of 3` after the second call, and no notice shows after `closeMsg`

#### Scenario: Content is text

- **WHEN** a plugin calls `host.showMsg('<b>bold</b>')` and `host.showMsg('[:p "hello"]')`
- **THEN** the notices show the text `<b>bold</b>` and `[:p "hello"]`, and the stack holds no `b` or `p` element from either call

### Requirement: A plugin's styles

In the live web view, the host passed to `setup` SHALL provide `provideStyle(style)`, as Logseq 0.10.15's `logseq.provideStyle` adds a plugin's CSS to the page ([LSPlugin.core.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.core.ts#L289-L306), [helpers.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L264-L289)). `style` SHALL be a CSS string or an object with `key` and `style`. The host SHALL add the CSS in a `<style>` element that names the plugin, and SHALL insert each new element just before the page's link to the garden's `custom.css`, after the styles already provided, or at the end of the head when the page links no `custom.css`. A call whose `key` matches a style the same plugin provided earlier SHALL replace that style's text in place and add no element. A call whose CSS is not a string or holds only white space SHALL add nothing. `provideStyle` SHALL return the host. The styles SHALL stay across changes to the page, and the host SHALL remove a plugin's styles when it removes the plugin's regions: when `setup` throws and when the page unloads. A published site's host SHALL NOT provide `provideStyle`, so the published host module keeps its size budget. The host's `apiVersion` SHALL stay `1`.

#### Scenario: Finished tasks without a line through

- **WHEN** a plugin's `setup` calls `host.provideStyle('.done { text-decoration: none; }')` on a page with a finished task
- **THEN** the task's text shows without a line through, and the page's head holds a `<style>` element naming the plugin with that CSS

#### Scenario: The person's custom.css wins a tie

- **WHEN** the garden's `custom.css` sets a rule and a plugin provides a rule with the same selector and a different value
- **THEN** the plugin's `<style>` element comes after `lsg-site.css` and before the `custom.css` link, and the page shows the value from `custom.css`

#### Scenario: A keyed style is replaced

- **WHEN** a plugin calls `host.provideStyle({ key: 'theme', style: 'a { color: red; }' })` and then `host.provideStyle({ key: 'theme', style: 'a { color: blue; }' })`
- **THEN** the head holds one `<style>` element for that key, with the second CSS, in the place of the first

#### Scenario: Two plugins use the same key

- **WHEN** two plugins each provide a style with the key `theme`
- **THEN** each plugin's style stays, because a key names a style within its own plugin only

#### Scenario: Styles without a key add up

- **WHEN** a plugin calls `host.provideStyle` twice with CSS strings
- **THEN** the head holds both elements, in the order of the calls

#### Scenario: Calls chain

- **WHEN** a plugin calls `host.provideStyle('a {}').provideStyle({ key: 'k', style: 'b {}' })`
- **THEN** both styles are added

#### Scenario: Empty style

- **WHEN** a plugin calls `host.provideStyle('  ')` or `host.provideStyle({ key: 'k', style: '' })`
- **THEN** the head holds no new element

#### Scenario: Styles stay across a change from Neovim

- **WHEN** a plugin provides a style and the person changes a block in Neovim
- **THEN** the style stays in its place before the `custom.css` link

#### Scenario: Setup fails after providing a style

- **WHEN** a plugin's `setup` provides a style and then throws
- **THEN** the host removes the plugin's style elements and logs the error, and other plugins' styles stay

### Requirement: Making a page from a plugin

In the live web view, the host SHALL provide `host.createPage(name, properties, options)`, as Logseq 0.10.15's `logseq.Editor.createPage` makes a page ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L555-L570), [page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L125-L175)). It SHALL return a promise of the page in the shape `host.getPage` returns, or `null`. When `host.getPage` would find a page for `name` as given, the call SHALL answer with that page and change nothing; this covers every page `host.getPage` finds, such as a page with a file, a page only a link, tag or property value names, an alias, a namespace parent, a journal with or without a file, today's journal, a property key's page and the pages Logseq makes in every graph, and it finds no page hidden by `:hidden`, as `host.getPage` doesn't. Otherwise Logseq cleans the title by trimming it and taking off `[[ ]]` around it, `#` before it and one slash at either end. When the cleaned title finds a page with a file, the call SHALL answer with that page and change nothing, and with `redirect` open it as below, as Logseq's `create!` changes only an empty page. Otherwise, when `properties` holds at least one property, `lsg lsp` SHALL write the file Logseq writes for the new page, at the path a link to the page opens: the property lines, in the order the plugin gave them, each key in lower case with spaces as `-` and a list value as its distinct items in `[[ ]]` joined with `, `, each line ending in a line break. Logseq adds no empty block after the properties, because the properties block already makes the page non-empty, so `options.createFirstBlock` and `options.journal` SHALL change nothing. A call without properties SHALL write no file, as Logseq writes none for a page whose only block is empty ([file.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/file.cljs#L45-L70)). A garden whose `:file/name-format` is `:legacy`, where Logseq also writes a `title::` property for some titles, SHALL get the same file as any other garden. The answer SHALL be the new page, with its file when one was written. Unless `options.redirect` is `false`, the Neovim that leads the view SHALL open the page's file while following is on, as a click on a link to it does, and the browser SHALL go to the page. A page without properties, whose file isn't written, SHALL show as an empty page, as the requirement `An empty page for a name no page has` of `live-web-view` says, so the browser goes there as Logseq goes to the new page. The call SHALL answer `null` and write nothing when the name is empty after cleaning, when `options.format` is given and is not `markdown`, when a file already exists at the path, or when a Neovim buffer holds the path. A property whose key is empty or holds `:` or a line break, or whose value is `null`, an object or text with a line break, SHALL be left out. When the server refuses the request or does not answer, the promise SHALL settle with `null`. A published site's host SHALL NOT provide `createPage`.

#### Scenario: A page that exists answers as it is

- **WHEN** the garden has `pages/Project Alpha.md` and a plugin calls `host.createPage("project alpha", { status: "new" })`
- **THEN** the answer is the page `project alpha` with its file, the file is unchanged, and no editor opens anything

#### Scenario: An alias answers with the alias's page

- **WHEN** `pages/Apple.md` has `alias:: Pomme` and a plugin calls `host.createPage("Pomme")`
- **THEN** the answer is the page `pomme` with no file and `alias` naming `apple`, and no file is written

#### Scenario: A page with properties gets Logseq's file

- **WHEN** a plugin calls `host.createPage("Book", { author: "Ann", tags: ["Reading", "[[Fiction]]"] }, { redirect: false })`
- **THEN** `pages/Book.md` holds the lines `author:: Ann` and `tags:: [[Reading]], [[Fiction]]`, in that order and nothing else, and the answer is the page `book` with those properties and that file

#### Scenario: Properties keep the plugin's order

- **WHEN** a plugin calls `host.createPage("Book", { year: 1965, author: "Ann" }, { redirect: false })`
- **THEN** `pages/Book.md` holds `year:: 1965` and then `author:: Ann`

#### Scenario: A cleaned name finds a page with a file

- **WHEN** the garden has `pages/Fruit.md` and a plugin calls `host.createPage("[[Fruit]]", { a: "b" }, { redirect: false })`
- **THEN** the answer is the page `fruit`, and the file is unchanged

#### Scenario: A page only a link names

- **WHEN** a block writes `[[Someday]]`, no file has that title, and a plugin calls `host.createPage("Someday", { a: "b" })`
- **THEN** the answer is the page `someday` with no file, and no file is written, as `getPage` finds the name as given

#### Scenario: A page without properties writes no file

- **WHEN** a plugin calls `host.createPage("Someday", {}, { redirect: false })` and no page has that name
- **THEN** no file is written, and the answer is the page `someday` with no file

#### Scenario: A namespaced page

- **WHEN** a plugin calls `host.createPage("Books/Dune", { author: "Herbert" }, { redirect: false })`
- **THEN** `pages/Books___Dune.md` holds the property, and no file is written for `Books`

#### Scenario: Redirect opens the page

- **WHEN** following is on and a plugin calls `host.createPage("Book", { author: "Ann" })`
- **THEN** the leading Neovim opens `pages/Book.md`, and the browser goes to the page `Book`

#### Scenario: Redirect opens a page without properties

- **WHEN** following is on and a plugin calls `host.createPage("Reading List")` with no properties, and no page has that name
- **THEN** no file is written, the leading Neovim opens `pages/Reading List.md`, and the browser goes to an empty page titled `Reading List`

#### Scenario: An open buffer holds the path

- **WHEN** Neovim has an empty, unsaved buffer at `pages/Book.md` and a plugin calls `host.createPage("Book", { author: "Ann" })`
- **THEN** the answer is `null` and no file is written

#### Scenario: Another format

- **WHEN** a plugin calls `host.createPage("Book", { author: "Ann" }, { format: "org" })`
- **THEN** the answer is `null` and no file is written

### Requirement: Moving a block from a plugin

In the live web view, the host SHALL provide `host.moveBlock(src, target, options)`, which asks the editor to move the block `src` names, with all its children, next to or under the block `target` names, as Logseq 0.10.15's `logseq.Editor.moveBlock` does ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L686-L700), [dnd.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)), and returns a promise. `src` and `target` SHALL each be a uuid or a name `host.block` returns. The block SHALL go right before the target, at its level, when `options.before` is true, whether or not the target is the first block in its list; as the target's first child when only `options.children` is true; and after the target and its children, at the target's level, otherwise. The move SHALL be one edit of the Neovim buffer, the `drop` edit the live view's drag sends, so one undo in Neovim puts the block back; each moved line SHALL keep its indentation relative to the block, and the buffer SHALL stay unsaved. The server SHALL follow each name from an older version to the page's latest version, as for `host.edit`, and the promise SHALL settle with `{ landed: false, reason: "stale" }` without asking Neovim when either name is stale. When the target is the block or inside it, nothing SHALL move, Neovim SHALL receive no request, and the promise SHALL settle with `landed: true`, as Logseq does nothing then. When a uuid names no block on the page the live view shows, such as a block on another page, nothing SHALL move, the host SHALL log a warning under the plugin's id, and the promise SHALL settle with `{ landed: false, reason: "refused" }`. The host SHALL settle `refused` and `timeout` as for `host.edit`. When the editor's next change shows the move, the promise SHALL settle with `{ landed: true, block }`, where `block` names the moved block at its new line in the version that holds it. A published site's host SHALL NOT provide `moveBlock`.

Moving a block decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Move a block before another

- **WHEN** the page holds `- a`, `- b` with the child `b1`, and `- c`, and a plugin calls `host.moveBlock` with c's name, a's name and `{ before: true }`
- **THEN** the buffer holds `- c`, `- a`, `- b` and `b1`, unsaved, and the promise settles with `landed: true` and c's name at line 1

#### Scenario: Before a block that is not the first in its list

- **WHEN** a plugin calls `host.moveBlock` with `{ before: true }` and a target that has a sibling above it
- **THEN** the block sits right before the target, after the sibling and its children, at the target's level

#### Scenario: Move a block to be a first child

- **WHEN** a plugin calls `host.moveBlock` with c's name, b's name and `{ children: true }`, and b has the child `b1`
- **THEN** c is b's first child, before `b1`, at `b1`'s indentation

#### Scenario: Move a block after another and its children

- **WHEN** a plugin calls `host.moveBlock` with a's name and b's name and no options, and b has children
- **THEN** a follows b's last child, at b's level, in one edit

#### Scenario: A target inside the moved block

- **WHEN** a plugin calls `host.moveBlock` with b's name and the name of b's child
- **THEN** the buffer is unchanged, Neovim receives no request, and the promise settles with `landed: true`

#### Scenario: Names from older versions

- **WHEN** a plugin holds names without a uuid for two blocks, the person types a new block above both in Neovim, and the plugin moves one before the other
- **THEN** the server follows both names, and the block moves before the other

#### Scenario: A target changed since its name

- **WHEN** a plugin holds a target's name without a uuid, the person then types in the target's first line, and the plugin calls `host.moveBlock` with it
- **THEN** the promise settles with `landed: false` and reason `stale`, and Neovim receives no request

#### Scenario: A block on another page

- **WHEN** a plugin calls `host.moveBlock` with the uuid of a block on another page
- **THEN** nothing moves, the browser's console shows a warning that names the plugin, and the promise settles with `landed: false` and reason `refused`

### Requirement: A plugin's buttons in the header and beside the page title

In the live web view, the host passed to `setup` SHALL provide `registerUIItem(type, { key, template })` and `provideModel(model)`, as Logseq 0.10.15's `logseq.App.registerUIItem` and `logseq.provideModel` do ([LSPlugin.user.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L193-L204), [LSPlugin.user.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L590-L593)).

`registerUIItem` SHALL draw `template`, an HTML string, in an item of its own: for `type` `toolbar`, in the site header just before More, as Logseq's header draws its `:toolbar` items before its menu ([header.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/header.cljs#L258)); for `type` `pagebar`, beside the page's title, as Logseq draws its `:pagebar` items next to the title ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L480-L484)). Items of one type SHALL be ordered by key, as Logseq sorts them, and items with one key from different plugins by plugin id ([plugins.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins.cljs#L1119)). A call whose key matches an item the same plugin registered SHALL replace that item, and one with an empty template SHALL remove it. A call with another type, or without a key or a string template, SHALL draw nothing. The call SHALL return a function that removes the item. The host SHALL drop `<script>` elements, `on…` attributes and `javascript:` links from the template, as Logseq's sanitizer does.

`provideModel` SHALL add the functions of `model` to the plugin's model, keeping those added earlier under other names, and SHALL return the host. When an event of a type Logseq listens for (`click`, `dblclick`, `contextmenu`, `focus`, `focusin`, `focusout`, `blur`, `keydown`, `keyup`, `keypress`, `change` or `input`) reaches an element inside an item, the host SHALL find the nearest element, from the event's target up to the item, with `data-on-<type>`, and call the model's function of that name once with `{ type, value, id, className, dataset }` of that element, plus `rect` when it has `data-rect`, as Logseq's `transformableEvent` does ([helpers.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L432-L462)). The element's `data-prevent-default="true"` SHALL prevent the event's default action. An error the function throws, a promise it returns that rejects, or a name the model lacks SHALL be logged under the plugin's id and SHALL leave the page and other plugins working.

The items SHALL stay when the page changes, including when the view redraws the whole page. The items beside the title SHALL hide while the view is zoomed into a block, as Logseq draws no page head for a block. The host SHALL remove a plugin's items when the reader leaves the page and when the plugin's `setup` throws. A published site's host SHALL NOT provide either call. The host's `apiVersion` SHALL stay `1`.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply: the items act on the page the view already shows.

#### Scenario: A button in the header

- **WHEN** a plugin calls `host.registerUIItem('toolbar', { key: 'review', template: '<a data-on-click="openReview">Review</a>' })` and `host.provideModel({ openReview })`, and the person clicks Review
- **THEN** Review shows in the header just before More, and `openReview` runs once with an event whose `type` is `click` and whose `dataset` holds `onClick: 'openReview'`

#### Scenario: A button beside the page title

- **WHEN** a plugin registers a `pagebar` item on the page `Fruit`
- **THEN** the item shows beside the title `Fruit`, and a right-click on the item doesn't open the page menu

#### Scenario: Items ordered by key

- **WHEN** one plugin registers the toolbar key `zeta` and another then registers `alpha`
- **THEN** the header shows `alpha` before `zeta`

#### Scenario: Same key replaces

- **WHEN** a plugin registers the key `review` twice with different templates
- **THEN** the header shows one item, with the second template

#### Scenario: Two plugins with one key

- **WHEN** two plugins each register the toolbar key `review`
- **THEN** both items show, ordered by plugin id, because a key names an item within its own plugin only

#### Scenario: Empty template removes

- **WHEN** a plugin registers the key `review` and then registers it again with the template `''`
- **THEN** the header shows no item for `review`

#### Scenario: Removing an item

- **WHEN** a plugin calls the function `registerUIItem` returned
- **THEN** the item no longer shows

#### Scenario: Scripts and handlers dropped

- **WHEN** a template holds a `<script>` element and an `onclick` attribute
- **THEN** the item shows the rest of the template without them, and neither runs

#### Scenario: A missing model function

- **WHEN** the person clicks an element whose `data-on-click` names a function the plugin's model lacks, or one that throws
- **THEN** the host logs the problem under the plugin's id, and the person can click the plugin's other buttons

#### Scenario: Prevent the default action

- **WHEN** the person clicks a link in an item that carries `data-on-click` and `data-prevent-default="true"`
- **THEN** the model's function runs and the browser doesn't follow the link

#### Scenario: Items stay across a change from Neovim

- **WHEN** a plugin registers a toolbar and a pagebar item and the person changes the page in Neovim, including a change that redraws the whole page
- **THEN** both items still show, once each

#### Scenario: No pagebar items while zoomed

- **WHEN** the view is zoomed into a block
- **THEN** the pagebar items are hidden and the toolbar items still show

#### Scenario: Setup fails after registering an item

- **WHEN** a plugin's `setup` registers an item and then throws
- **THEN** the item doesn't show, the host logs the error, and other plugins' items stay

#### Scenario: Published host offers neither call

- **WHEN** a plugin's `setup` runs on a published page
- **THEN** `host.registerUIItem` and `host.provideModel` are undefined

### Requirement: Renaming a page from a plugin

In the live web view, the host SHALL provide `host.renamePage(oldName, newName)`, which renames the page `oldName` names to `newName`, as Logseq 0.10.15's `logseq.Editor.renamePage` runs `rename!` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L578-L579), [page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs)), and returns a promise. The host SHALL trim both names, as `rename!` does. `lsg lsp` SHALL find the page as `host.getPage` finds it, plan the rename as `textDocument/rename` plans it, renaming the page's file, its namespace children and every link, tag and property value that names it, or merging it into a page that already has the new name, and send the plan to Neovim as one `workspace/applyEdit` with no question, as Logseq asks none. The Neovim whose buffer holds the page's file SHALL apply the edit, or, when none holds it, the Neovim that opened the live view last. The edit SHALL reach every file it changes, whether a buffer holds the file or not, and leave each one unsaved. When Neovim has applied the edit, the promise SHALL settle with `{ landed: true }`. When the edit gives the file of the page the view shows a new name, or merges that page into another, the browser SHALL then go to that page's new address; otherwise the browser SHALL stay on its page. A published site's host SHALL NOT provide `renamePage`.

The call SHALL settle otherwise in these cases:

- A new name equal to the page's name SHALL change nothing and settle with `{ landed: true }`.
- An empty new name SHALL show the error "Please use a valid name, empty name is not allowed!", as Logseq does, send nothing, and settle with `{ landed: false, reason: "refused" }`.
- A name that finds no page, a name that finds a page with a file only through an alias, and a rename `textDocument/rename` refuses, such as a new name that is a journal date or a page another Neovim holds with unsaved changes, SHALL send nothing, log a warning under the plugin's id with the reason, and settle with `{ landed: false, reason: "refused" }`.
- A rename Neovim doesn't apply, and a call with no Neovim connected, SHALL settle with `{ landed: false, reason: "refused" }`.
- A rename Neovim doesn't answer in time SHALL settle with `{ landed: false, reason: "timeout" }`.

The page cases of Logseq parity, with the page each name finds:

- a page with a file, a namespace parent with a file, and a name in a different letter case from the page's title find that page, and the rename takes its file;
- a page only a link, a tag or a property value names, and a namespace parent with no file, are renamed by their references alone, as Logseq renames a page with no file;
- an alias is refused, because Logseq renames the alias's own page, which `lsg` doesn't keep;
- a journal, with a file or without one, follows `textDocument/rename`, which refuses a journal without a file and a new name that is a journal date;
- a page hidden by `public:: false` is renamed like any other, since `public::` only keeps it out of a published site; a page hidden by `:hidden` finds no page, as `host.getPage` finds none, and is refused;
- a property key's page and the pages Logseq makes in every graph, such as `TODO`, are renamed by their references, as `textDocument/rename` plans them: `[[TODO]]` changes and a task's `TODO` marker stays.

#### Scenario: Rename a page no buffer holds

- **WHEN** the view shows `Fruit`, `pages/Apple.md` and its namespace child `pages/Apple___Red.md` are in no buffer, `pages/Orchard.md` links both, and a plugin calls `host.renamePage("apple", "Pear")`
- **THEN** the view's Neovim gets one edit that gives the files the names `Pear` and `Pear/Red` and changes Orchard's links, the promise settles with `landed: true`, and the browser stays on `Fruit`

#### Scenario: Rename the page the view shows

- **WHEN** a plugin calls `host.renamePage("FRUIT", "Pear")` while the view shows `Fruit`
- **THEN** the Neovim that holds `Fruit` renames it and the links to it, and the browser goes to `Pear`

#### Scenario: Rename the namespace parent of the page the view shows

- **WHEN** the view shows `Tree/Fruit`, `Tree` has no file, and a plugin calls `host.renamePage("tree", "Plant")`
- **THEN** the file of `Tree/Fruit` gets the name of `Plant/Fruit`, and the browser goes to `Plant/Fruit`

#### Scenario: Rename a page only links name

- **WHEN** only `[[Apple]]` and `#apple` in `Orchard` name `Apple`, and a plugin calls `host.renamePage("Apple", "Pear")`
- **THEN** Orchard holds `[[Pear]]` and `#Pear`, and no file is made

#### Scenario: Merge with no question

- **WHEN** `Apple` and `Pear` each have a file, and a plugin calls `host.renamePage("Apple", "pear")`
- **THEN** no dialog opens, `pages/Apple.md` is gone, and `pages/Pear.md` holds the blocks of both

#### Scenario: An empty name

- **WHEN** a plugin calls `host.renamePage("Pear", " ")`
- **THEN** the view shows "Please use a valid name, empty name is not allowed!", Neovim receives no request, and the promise settles with `landed: false` and reason `refused`

#### Scenario: A rename lsg refuses

- **WHEN** a plugin calls `host.renamePage` with a name no page has, with an alias, or with a new name that is a journal date
- **THEN** Neovim receives no request, the browser's console shows a warning that names the plugin and the reason, and the promise settles with `landed: false` and reason `refused`

### Requirement: Folding a block from a plugin

In the live web view, the host SHALL provide `host.setBlockCollapsed(block, flag)`, as Logseq 0.10.15's `logseq.Editor.setBlockCollapsed` does ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L718-L731), [`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L728-L739)), returning a promise. `block` SHALL be a block name, or a block's `uuid` as a string. `flag` SHALL be `true`, `false`, `'toggle'`, or an object whose `flag` holds one of them. `'toggle'` SHALL fold a block whose own lines hold `collapsed:: true` and open any other; any other value SHALL fold when it is truthy and open the block otherwise, as Logseq's `(boolean flag)` does.

The host SHALL read the block as `host.text` does, then post the block's line and the version that read returned, with the new fold, to `POST /_lsg/live/fold`, the request a click on a block's arrow sends, so that `lsg lsp` adds or removes the block's `collapsed:: true` line as it does for the arrow. The promise SHALL settle with `{ landed: true, block }` when the edit lands or the block already has the fold asked for, where `block` names the block in the version that holds the fold and keeps a `uuid` the plugin passed, and otherwise with `{ landed: false, reason }`, with `stale`, `refused` or `timeout` as `host.edit` settles them. The buffer SHALL stay unsaved. A block without children SHALL stay open when the flag folds it, and the promise SHALL settle with `landed: true`, as Logseq's `collapse-block!` folds only a block `collapsable?` accepts ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3395-L3504)). A published site's host SHALL NOT provide `setBlockCollapsed`.

Folding a block decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Fold a block

- **WHEN** a plugin calls `host.setBlockCollapsed` with the uuid of the block `Plants`, which has the child `Water`, and `true`
- **THEN** the Neovim buffer holds `collapsed:: true` after the block's properties, unsaved, the block folds in the browser, and the promise settles with `landed: true` and the block's uuid

#### Scenario: Unfold a block

- **WHEN** a plugin calls `host.setBlockCollapsed` with a block that has `collapsed:: true` and `{ flag: false }`
- **THEN** the buffer holds the block without its `collapsed::` line, and the promise settles with `landed: true`

#### Scenario: Toggle a block

- **WHEN** a plugin calls `host.setBlockCollapsed` with `'toggle'` on a block with children and no `collapsed::` line, and again with `'toggle'` once that lands
- **THEN** the first call adds `collapsed:: true` and the second removes it

#### Scenario: A block without children

- **WHEN** a plugin calls `host.setBlockCollapsed` with `true` on a block that has no children
- **THEN** the buffer is unchanged, Neovim receives no edit, and the promise settles with `landed: true`

#### Scenario: Someone typed first

- **WHEN** the person types in the block after the host read it and before the fold request reaches `lsg lsp`
- **THEN** the promise settles with `landed: false` and reason `stale`, and the person's typing stays

#### Scenario: Published host

- **WHEN** a plugin's `setup` runs on a published page
- **THEN** `host.setBlockCollapsed` is undefined

### Requirement: Inserting a tree of blocks from a plugin

In the live web view, the host SHALL provide `host.insertBatch(block, batch, options)`, which asks the editor to add a tree of new blocks next to or under the block `block` names, as Logseq 0.10.15's `logseq.Editor.insertBatchBlock` does ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L649-L665)), and returns a promise. `block` SHALL be a uuid or a name `host.block` returns. `batch` SHALL be one block or a list of blocks, each `{ content, properties, children }`, where `children` is a list of blocks of the same shape. The tree SHALL go after the block and its children, at its level, when `options.sibling` is true; after the block before it, at that block's level, when `options.sibling` and `options.before` are true, which is right before the block when it has a sibling above it, after its parent and the parent's children when it is a first child, and at the top of the page when it is the page's first block; as the block's first children when `options.sibling` is false; and, when `options.sibling` is left out or null, as the block's first children when it has children and after the block otherwise. `options.before` without `options.sibling` SHALL change nothing, as in Logseq. A top-level block SHALL take the indentation of the block's existing children, or one tab more than the block's when it has none, for children, or the block's indentation for siblings, and each level of `children` SHALL add one tab. Each block's `properties` SHALL become property lines under its first line, written as `host.upsertBlockProperty` writes one, with keys in lower case and a space in a key written as `-`, where Logseq would write a key no parser reads, and a list value written as page references joined by `, `. Without `options.keepUUID`, the host SHALL drop the `id` property from `properties` and the first `id::` line from `content`; with it, an `id` SHALL stay, a kept `id` that is not a UUID SHALL settle `{ landed: false, reason: "refused" }` without asking Neovim, as Logseq throws, and when an `id` is already on the page or appears twice in the batch, nothing SHALL change, Neovim SHALL receive no request, and the promise SHALL settle with `{ landed: false, reason: "refused" }`. The tree SHALL be one edit of the Neovim buffer, so one undo in Neovim removes all of it, and the buffer SHALL stay unsaved. The host SHALL name and send the edit, follow the name, and settle `stale`, `refused` and `timeout`, as for `host.insert`. A `batch` that holds no block, or a block whose `content` is not a string, SHALL settle `{ landed: false, reason: "refused" }` without asking Neovim. When the editor's next change holds the tree, the promise SHALL settle with `{ landed: true, blocks }`, where `blocks` names each new top-level block in the version that holds it, with `uuid` taken from its kept `id` or `null`. A published site's host SHALL NOT provide `insertBatch`.

Inserting blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Add an outline under a block

- **WHEN** the page holds `- a` with no children, and a plugin calls `host.insertBatch` with a's name, the batch `[{ content: "x", children: [{ content: "y" }] }, { content: "z" }]` and `{ sibling: false }`
- **THEN** the buffer holds `- a`, then `x` indented one tab, `y` indented two tabs and `z` indented one tab, unsaved, and the promise settles with `landed: true` and the names of `x` and `z`

#### Scenario: One undo removes the tree

- **WHEN** a plugin's `host.insertBatch` lands a tree of three blocks and the person presses `u` in Neovim
- **THEN** the buffer holds the page as it was before the call

#### Scenario: Siblings after a block with children

- **WHEN** a plugin calls `host.insertBatch` with `{ sibling: true }` on a block that has children
- **THEN** the tree follows the block's last child, at the block's level

#### Scenario: Before a block with a sibling above it

- **WHEN** a plugin calls `host.insertBatch` with `{ sibling: true, before: true }` on a block that has a sibling above it
- **THEN** the tree sits right before the block, after the sibling and its children, at the block's level

#### Scenario: Before a first child

- **WHEN** a plugin calls `host.insertBatch` with `{ sibling: true, before: true }` on a block that is its parent's first child
- **THEN** the tree follows the parent and all its children, at the parent's level

#### Scenario: Sibling left out

- **WHEN** a plugin calls `host.insertBatch` without `sibling`, once on a block with children and once on a block without
- **THEN** the first tree becomes the block's first children, and the second follows the block at its level

#### Scenario: Before alone

- **WHEN** a plugin calls `host.insertBatch` with `{ before: true }` on a block with children
- **THEN** the tree goes where it goes without `before`: the block's first children

#### Scenario: Properties become property lines

- **WHEN** a plugin inserts the block `{ content: "Read", properties: { "Due Date": "2027-01-05", tags: ["book", "[[later]]"] } }`
- **THEN** the new block's lines are `- Read`, `due-date:: 2027-01-05` and `tags:: [[book]], [[later]]`

#### Scenario: An id without keepUUID

- **WHEN** a plugin inserts a block whose `properties` hold `id` and whose `content` holds an `id::` line, without `keepUUID`
- **THEN** the new block has no `id::` line, and its name's `uuid` is `null`

#### Scenario: An id with keepUUID

- **WHEN** a plugin inserts a block whose `properties` hold an `id` no block on the page has, with `keepUUID: true`
- **THEN** the new block has that `id::` line, and its name's `uuid` is that id

#### Scenario: An id already on the page

- **WHEN** a plugin inserts a block with `keepUUID: true` and an `id` that a block on the page already has
- **THEN** the buffer is unchanged, Neovim receives no request, and the promise settles with `landed: false` and reason `refused`

#### Scenario: A name changed since it was taken

- **WHEN** a plugin holds a name without a uuid, the person then types in that block's first line in Neovim, and the plugin calls `host.insertBatch` with it
- **THEN** the promise settles with `landed: false` and reason `stale`, and Neovim receives no request

### Requirement: Typing at the caret from a plugin

In the live web view, the host SHALL provide `host.insertAtEditingCursor(text)`, `host.getEditingCursorPosition()` and `host.getEditingBlockContent()`, each returning a promise, as Logseq 0.10.15's `logseq.Editor.insertAtEditingCursor`, `getEditingCursorPosition` and `getEditingBlockContent` do ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L610-L618), [`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L505-L526)). Each SHALL act on the block editor open in the page's outline, and SHALL change nothing when no editor is open.

- `host.insertAtEditingCursor(text)` SHALL put `text` at the start of the editor's selection, keep any selected text after it, leave the caret after the inserted text and give the editor the focus, as Logseq's `simple-insert!` does ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L409-L434)). It SHALL insert the text as the editor inserts pasted text, so the text field's undo history holds it, `Mod+Z` takes it back with anything typed after it, as the editor's `Mod+Z` takes back typing by saving the block and asking Neovim to undo, and the text reaches Neovim when the person leaves the block, as typed text does. It SHALL settle with `true` when the editor took the text, and with `false` when no editor is open, the editor's save is on its way, or `text` is not a string.
- `host.getEditingCursorPosition()` SHALL settle with `{ pos, left, top, rect }`, where `pos` is the caret's offset in the editor's text, `left` and `top` are where the caret is drawn, measured in pixels from the editor's top-left corner to the top of the caret's line, and `rect` is the editor's bounding rectangle in the window, with `left`, `top`, `right`, `bottom`, `width`, `height`, `x` and `y`, as Logseq's `get-caret-pos` answers ([`cursor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/cursor.cljs#L24-L48)). With no editor open it SHALL settle with `null`.
- `host.getEditingBlockContent()` SHALL settle with the editor's text as it stands, unsaved typing included, or with `null` when no editor is open.

A published site's host SHALL NOT provide these calls. They decide no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Type at the caret from a key

- **WHEN** the person types `Call Ann ` in a block, presses a plugin's key bound with `mode: 'editing'`, and its callback calls `host.insertAtEditingCursor('at 10:30')`
- **THEN** the editor stays open and reads `Call Ann at 10:30` with the caret at its end, and the promise settles with `true`

#### Scenario: The person keeps typing

- **WHEN** a plugin inserted `at 10:30` at the caret and the person types ` today` and leaves the block
- **THEN** the Neovim buffer holds `Call Ann at 10:30 today`, unsaved

#### Scenario: Undo takes the inserted text back

- **WHEN** a plugin inserted `at 10:30` at the caret and the text field's undo runs
- **THEN** the editor reads `Call Ann ` again

#### Scenario: Selected text stays after the inserted text

- **WHEN** the editor reads `Call Ann` with `Ann` selected and a plugin calls `host.insertAtEditingCursor('Bo ')`
- **THEN** the editor reads `Call Bo Ann` with the caret after `Bo `

#### Scenario: Read the caret and the unsaved text

- **WHEN** the person typed `Call Ann` in the editor without leaving it, the caret is after `Call`, and a plugin calls `host.getEditingCursorPosition()` and `host.getEditingBlockContent()`
- **THEN** the first settles with `pos` `4`, a `left` and a `top` inside the editor's `rect`, and the second settles with `Call Ann`

#### Scenario: No editor open

- **WHEN** no block editor is open and a plugin calls the three calls
- **THEN** the page is unchanged, and they settle with `false`, `null` and `null`

#### Scenario: Published host

- **WHEN** a plugin's `setup` runs on a published page
- **THEN** `host.insertAtEditingCursor`, `host.getEditingCursorPosition` and `host.getEditingBlockContent` are undefined

### Requirement: Opening a page from a plugin

In the live web view, the host SHALL provide `host.openPage(name, { anchor, replace })`, which goes to the page `name` finds, as Logseq 0.10.15's `logseq.App.pushState('page', { name }, { anchor })` runs `redirect-to-page!` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L460-L478)), and returns a promise. `lsg lsp` SHALL find the page as `host.getPage` finds it and answer with the page's address in the live view. The browser SHALL then go there as a click on a link to the page goes: it SHALL tell `lsg lsp`, which opens the page in Neovim while Neovim's following switch is on, and load the address with a new history entry, or in place of the current one when `replace` is `true`, as Logseq's `replaceState` does. An `anchor` of the form `ls-block-<uuid>` SHALL become the fragment `#block-<uuid>`, which marks the block with that `id::`; any other anchor SHALL become the fragment as it is. When the address is the page shown, the browser SHALL stay, and go to the anchor's fragment when there is one. The promise SHALL settle with `true` when the browser goes or stays on the page, and with `false` otherwise.

The host SHALL also provide `host.pushState(route, params, query)` and `host.replaceState(route, params, query)` with Logseq's arguments: for the route `page` they SHALL call `host.openPage(params.name, { anchor: query?.anchor, replace })`. Any other route, and a `page` route with no name, SHALL log a warning under the plugin's id, go nowhere and settle with `false`.

A name that no page has SHALL go to an empty page titled as given, as Logseq's page view adds such a page and shows it with one empty block, at the address the page's file will have once saved, as the requirement `An empty page for a name no page has` of `live-web-view` says; Neovim SHALL open that file, unwritten, while following is on. A name whose file already exists at the path a link to the name opens, but that finds no page, SHALL find no page, so an empty page never stands in for a file.

A name that is not a string or is empty, and a page the live view draws no address for SHALL log a warning under the plugin's id that names the page, go nowhere and settle with `false`.

A published site's host SHALL NOT provide `openPage`, `pushState` or `replaceState`.

The page cases of Logseq parity, with where each name goes:

- a page with a file, and a name in a different letter case from the page's title, go to that page;
- a page only a link, a tag or a property value names, and a namespace parent with no file, go to the page the live view draws for the name;
- an alias goes to the page that lists it, as a link to the alias does in the live view, since the live view draws no page for an alias;
- a journal with a file goes to it, and a journal title in the garden's format with no file goes to an empty journal page, as Logseq shows one;
- a page hidden by `public:: false` is opened like any other, since `public::` only keeps it out of a published site; a page hidden by `:hidden` is no page Logseq knows, so its name goes to an empty page, as a name no page has does;
- a property key's page goes to the page the live view draws for the name, and a page Logseq creates in every graph, such as `TODO`, goes there when something names it, and otherwise to an empty page titled as Logseq spells it;
- a name no page has goes to an empty page titled as given.

#### Scenario: Open a page by its name

- **WHEN** the view shows `Fruit`, following is on, and a plugin calls `host.openPage("apple")` for the page `Apple`
- **THEN** the browser loads `Apple`, Neovim opens `pages/Apple.md`, the promise settles with `true`, and Back returns to `Fruit`

#### Scenario: Replace the history entry

- **WHEN** a plugin calls `host.replaceState("page", { name: "Apple" })` while the view shows `Fruit`
- **THEN** the browser loads `Apple`, and Back doesn't return to `Fruit`

#### Scenario: Open a page at a block

- **WHEN** a plugin calls `host.pushState("page", { name: "Apple" }, { anchor: "ls-block-<uuid>" })` for a block of `Apple` with that `id::`
- **THEN** the browser loads `Apple` at `#block-<uuid>`

#### Scenario: Open an alias

- **WHEN** `Apple` lists `alias:: Pomme`, and a plugin calls `host.openPage("pomme")`
- **THEN** the browser loads `Apple`

#### Scenario: Open a page only links name

- **WHEN** only `[[Orchard]]` in `Fruit` names `Orchard`, and a plugin calls `host.openPage("Orchard")`
- **THEN** the browser loads the page the live view draws for `Orchard`

#### Scenario: Open a journal with no file

- **WHEN** no file or link gives the journal of 2026-12-30 a page, and a plugin calls `host.openPage` with its title in the garden's format
- **THEN** the browser loads an empty journal page for that day

#### Scenario: Open a name no page has

- **WHEN** following is on and a plugin calls `host.openPage("Quince")`, a name no file, link, tag or property names
- **THEN** the browser loads an empty page titled `Quince` with one empty block, Neovim opens `pages/Quince.md` unwritten, and the promise settles with `true`

#### Scenario: A route the view can't open

- **WHEN** a plugin calls `host.pushState("all-pages")`
- **THEN** the browser stays, the console shows a warning that names the plugin, and the promise settles with `false`

### Requirement: Opening a page or block in the sidebar from a plugin

In the live web view, the host SHALL provide `host.openInSidebar(target)`, which opens a page or a block in the right sidebar, as Logseq 0.10.15's `logseq.Editor.openInRightSidebar` runs `open-block-in-sidebar!` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L581-L586)), and returns a promise. Logseq names a page by its uuid; `lsg` gives pages no uuids, so a page SHALL be named by its name. `target` SHALL be:

- a string in uuid form, or a block name with a `uuid`, naming the block with that `id::` on any page: `lsg lsp` SHALL answer with the address of the page that holds it, and the sidebar SHALL show the block as a Shift-click on a link to it shows it;
- a block name with only a `line` and `version`, naming a block of the page shown: the host SHALL Shift-click the block's bullet, as the block menu's Open in sidebar does;
- any other string, naming a page as `host.openPage` finds it: the sidebar SHALL show the page as a Shift-click on a link to it shows it.

The sidebar SHALL open with the new card first, and the person SHALL stay where they were in the main view. The promise SHALL settle with `true` when the sidebar shows the card, and with `false` otherwise. A target that finds no page or block SHALL log a warning under the plugin's id and open nothing. On a window too narrow for the sidebar the call SHALL open nothing, as Shift-click opens nothing there. The site's sidebar script SHALL take the requests `{ type: 'page', route }` and `{ type: 'block', route, block }` from a script, and the site's shell SHALL pass such a request on, loading the sidebar script on first use.

The page cases of Logseq parity are those of `host.openPage`: a page name finds the page `host.openPage` would go to, and warns where `host.openPage` warns.

#### Scenario: Open a page in the sidebar

- **WHEN** the view shows `Fruit` and a plugin calls `host.openInSidebar("apple")`
- **THEN** the sidebar opens with a card for `Apple`, the view still shows `Fruit`, and the promise settles with `true`

#### Scenario: Open a block of another page in the sidebar

- **WHEN** a block of `Apple` has `id:: <uuid>`, the view shows `Fruit`, and a plugin calls `host.openInSidebar("<uuid>")`
- **THEN** the sidebar opens with a card for that block

#### Scenario: Open a block of the page shown in the sidebar

- **WHEN** a plugin calls `host.openInSidebar(await host.currentBlock())` for a block with no `id::`
- **THEN** the sidebar opens with a card for that block

#### Scenario: A target that finds nothing

- **WHEN** a plugin calls `host.openInSidebar` with a uuid no block has
- **THEN** the sidebar doesn't change, the console shows a warning that names the plugin, and the promise settles with `false`

### Requirement: The live view's calls in alphabetical order

So that two pull requests that each add a plugin call change different lines, each list of calls that a new call extends SHALL hold one name to a line, in alphabetical order: the calls the live host module returns, the properties its `extend` adds to a plugin's host object, and the live view's calls in the published host's host object. The live host module's header SHALL name no call, and SHALL tell the next worker to add a call in its alphabetical place. A test SHALL fail when any of these lists is out of alphabetical order.

#### Scenario: A worker adds a call

- **WHEN** a worker adds a call to the live view's plugin host
- **THEN** the worker adds one line in each list the call belongs to, in its alphabetical place, and changes no comment that lists calls

#### Scenario: Two calls added side by side

- **WHEN** two pull requests each add a different call, at least one existing name sorts between the two new names, and one of the pull requests merges first
- **THEN** the other still merges into `main` without a conflict in the plugin host

#### Scenario: A call out of order

- **WHEN** a list of the live view's calls has a name before one that sorts ahead of it
- **THEN** the node tests fail, and the failing test's title names the list

### Requirement: Reading the garden's settings from a plugin

In the live web view, the host SHALL provide `host.getUserConfigs()`, which returns a promise that settles with the keys Logseq 0.10.15's `logseq.App.getUserConfigs()` answers ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L95-L110)), each read from the garden's `logseq/config.edn` at the time of the call, with Logseq's default where the file has no value:

- `preferredFormat`: `:preferred-format` in lower case, or `markdown`;
- `preferredWorkflow`: `now` when `:preferred-workflow` names `now` or `NOW`, `todo` for any other name, or `now`;
- `preferredTodo`: `LATER` for the `now` workflow and `TODO` for `todo`;
- `preferredDateFormat`: `:journal/page-title-format`, or `MMM do, yyyy`;
- `preferredStartOfWeek`: `:start-of-week` when it is an integer from 0 to 6, or `6`;
- `showBrackets`, `enabledJournals` and `enabledFlashcards`: `false` only when `:ui/show-brackets?`, `:feature/enable-journals?` or `:feature/enable-flashcards?` is `false`;
- `currentGraph`: the graph's address, `logseq_local_` followed by the garden's folder;
- `preferredThemeMode`: the theme the view draws, `light` or `dark`;
- `preferredLanguage`: the browser's language;
- `me`: `null`.

The host SHALL also provide `host.getCurrentGraph()`, which returns a promise that settles with `{ url, name, path }`, as Logseq's `logseq.App.getCurrentGraph()` answers ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L147-L153)): `url` is the graph's address, `name` the name of the garden's folder and `path` the garden's full folder.

When `lsg lsp` gives no answer, each call SHALL settle with `null`. A published site's host SHALL NOT provide `getUserConfigs` or `getCurrentGraph`.

#### Scenario: A garden with its own settings

- **WHEN** `logseq/config.edn` holds `:preferred-workflow :todo`, `:journal/page-title-format "yyyy-MM-dd"`, `:start-of-week 0` and `:feature/enable-flashcards? false`, and a plugin calls `host.getUserConfigs()`
- **THEN** the promise settles with `preferredWorkflow` `todo`, `preferredTodo` `TODO`, `preferredDateFormat` `yyyy-MM-dd`, `preferredStartOfWeek` `0` and `enabledFlashcards` `false`

#### Scenario: A garden without logseq/config.edn

- **WHEN** the garden has no `logseq/config.edn`, and a plugin calls `host.getUserConfigs()`
- **THEN** the promise settles with `preferredFormat` `markdown`, `preferredWorkflow` `now`, `preferredTodo` `LATER`, `preferredDateFormat` `MMM do, yyyy`, `preferredStartOfWeek` `6`, and `showBrackets`, `enabledJournals` and `enabledFlashcards` `true`

#### Scenario: A setting changed while the view is open

- **WHEN** a plugin has read `preferredTodo` `LATER`, the file then changes to `:preferred-workflow :todo`, and the plugin calls `host.getUserConfigs()` again
- **THEN** the promise settles with `preferredTodo` `TODO`

#### Scenario: The theme and the language

- **WHEN** the view draws the dark theme in a browser whose language is `de-DE`, and a plugin calls `host.getUserConfigs()`
- **THEN** the promise settles with `preferredThemeMode` `dark` and `preferredLanguage` `de-DE`

#### Scenario: The current graph

- **WHEN** the garden's folder is `/home/ada/notes`, and a plugin calls `host.getCurrentGraph()`
- **THEN** the promise settles with `url` `logseq_local_/home/ada/notes`, `name` `notes` and `path` `/home/ada/notes`

#### Scenario: No answer from the server

- **WHEN** `lsg lsp` answers the request with an error, and a plugin calls `host.getUserConfigs()` or `host.getCurrentGraph()`
- **THEN** the promise settles with `null`

### Requirement: Listing the pages in a namespace

In the live web view, the host SHALL provide `host.getPagesFromNamespace(ns)` and `host.getPagesTreeFromNamespace(ns)`, as Logseq 0.10.15's `logseq.Editor.getPagesFromNamespace` and `getPagesTreeFromNamespace` do ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L787-L797)). Logseq finds the page whose `:block/name` is `ns` in lower case and answers every page below it at every level, following the recursive `namespace` rule ([model.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1579), [rules.cljc](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc)). `host.getPagesFromNamespace(ns)` SHALL return a promise of a list of every page below `ns`, at every level; `host.getPagesTreeFromNamespace(ns)` SHALL return a promise of the pages directly below `ns`, each with `children`, the pages directly below it, in the same form, and `children` SHALL be an empty list for a page with nothing below it. Each level of the tree SHALL be sorted by name in lower case, as Logseq's `tree` sorts by `:block/name`, and the flat list SHALL be in the order of the tree read from top to bottom, each page before the pages below it. The pages SHALL be those the `{{namespace}}` hover in `lsg lsp` lists for `ns`: pages with a file, namespace parents with no file, and names only a link, tag or property value writes, with letter case ignored. Each page SHALL have the shape `host.getPage` returns for its name, plus `namespace: { name }`, the lower-case name of the page directly above it, where Logseq gives a database id. A string that names no namespace, such as a page with nothing below it or a name no page has, SHALL give an empty list, as Logseq does. A name that is not a string, a refusal or no answer from the server SHALL give `null`. Each answer SHALL be frozen through, as `host.getPage`'s is. A published site's host SHALL NOT provide either call.

The pages the [Logseq parity](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/logseq-parity.md) rule lists are covered by the scenarios below, except these: an alias is its own page in Logseq, so its name lists the pages whose names start with the alias and `/`, as any other name does; and the pages Logseq makes for property keys and in every graph, such as `TODO` and `Contents`, have no `/` in their names, so none is below a namespace. A property key with `/` in it, which Logseq would place in a namespace, is left out, as the `{{namespace}}` hover leaves it out.

#### Scenario: Every level, flat

- **WHEN** the garden has `pages/Books.md`, `pages/Books___Fiction.md` and `pages/Books___Fiction___Dune.md`, and a plugin calls `host.getPagesFromNamespace("Books")`
- **THEN** the promise settles with the pages `books/fiction` and `books/fiction/dune`, in that order, the first with `namespace: { name: "books" }` and the second with `namespace: { name: "books/fiction" }`

#### Scenario: Every level, as a tree

- **WHEN** the same garden, and a plugin calls `host.getPagesTreeFromNamespace("Books")`
- **THEN** the promise settles with one page, `books/fiction`, whose `children` hold `books/fiction/dune`, whose `children` are empty

#### Scenario: A page in host.getPage's shape

- **WHEN** `pages/Books___Fiction___Dune.md` has the page property `rating:: 5`, and a plugin lists the namespace `Books`
- **THEN** the page `books/fiction/dune` has `originalName: "Books/Fiction/Dune"`, `properties: { rating: "5" }` and `file: { path: "pages/Books___Fiction___Dune.md" }`

#### Scenario: A namespace parent with no file

- **WHEN** the garden has `pages/Books___Fiction___Dune.md` and no file titled `Books` or `Books/Fiction`, and a plugin calls `host.getPagesFromNamespace("books")`
- **THEN** the promise settles with `books/fiction`, with `file: null`, and `books/fiction/dune`

#### Scenario: Names only a link, tag or property value writes

- **WHEN** blocks write `[[Books/Dune]]`, `#[[Books/Emma]]` and `read:: [[Books/Ulysses]]`, no file has those titles, and a plugin calls `host.getPagesFromNamespace("Books")`
- **THEN** the promise settles with `books/dune`, `books/emma` and `books/ulysses`, each with `file: null` and `originalName` as the link spells it

#### Scenario: A name in a different letter case

- **WHEN** the garden has `pages/Books___Fiction.md` and a plugin calls `host.getPagesFromNamespace("BOOKS")`
- **THEN** the promise settles with `books/fiction`, with `originalName: "Books/Fiction"`

#### Scenario: A page hidden by public false or by hidden

- **WHEN** `pages/Books___Secret.md` has `public:: false`, `logseq/config.edn` hides `pages/drafts` with `:hidden`, `pages/drafts/Books___Draft.md` exists and no block links `Books/Draft`, and a plugin lists the namespace `Books`
- **THEN** the answer holds `books/secret`, as Logseq's editor shows a page that publishing leaves out, and no `books/draft`, since Logseq leaves a hidden folder out of the graph

#### Scenario: A journal

- **WHEN** the garden has `journals/2026_12_31.md` and no page's name starts with that journal's title and `/`, and a plugin calls `host.getPagesFromNamespace` with the journal's title
- **THEN** the promise settles with an empty list, and no journal appears below any namespace, since the garden's date format writes no `/` in a journal's title

#### Scenario: A page with nothing below it, and an unknown name

- **WHEN** a plugin calls `host.getPagesFromNamespace("Books/Fiction/Dune")`, whose page has nothing below it, and `host.getPagesTreeFromNamespace("Nowhere")`, a name no page has
- **THEN** each promise settles with an empty list

#### Scenario: Not a string

- **WHEN** a plugin calls `host.getPagesFromNamespace()` or `host.getPagesTreeFromNamespace(42)`
- **THEN** each promise settles with `null` and the host sends no request

#### Scenario: Unsaved text

- **WHEN** the person adds `rating:: 4` to `Books/Fiction/Dune` in Neovim without saving, and a plugin lists the namespace `Books`
- **THEN** the page `books/fiction/dune` has `properties.rating` `"4"`

#### Scenario: The published site

- **WHEN** a plugin runs on a page of a published site
- **THEN** its host object has neither `getPagesFromNamespace` nor `getPagesTreeFromNamespace`
