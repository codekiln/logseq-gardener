## ADDED Requirements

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

## MODIFIED Requirements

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

