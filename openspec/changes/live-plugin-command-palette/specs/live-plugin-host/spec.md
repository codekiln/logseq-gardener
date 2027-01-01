## ADDED Requirements

### Requirement: A plugin's commands in the command palette

In the live web view, the host SHALL provide `host.registerCommandPalette({ key, label, keybinding }, callback)`, which adds a command named `label` to the command palette, as Logseq 0.10.15's `registerCommandPalette` does ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L374-L389), [`plugin.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L289-L315)), and returns a function that removes the command. A `key` or `label` that is empty or not a string, or a callback that is not a function, SHALL register nothing and return a function that does nothing.

- The palette SHALL list a plugin's command with the view's own commands, under the id `plugin.<plugin id>/<key>`, in the same order and with the same filter as the view's commands. The palette SHALL list a command whose `keybinding.mode` is `editing` only in the block editor, one whose mode is `non-editing` only on a selection or on the page with neither, and any other command everywhere.
- Run from the block editor, the command SHALL save the block's text as leaving the editor does and close the editor, and once the page shows the saved text, the host SHALL call the callback once with `{ key, label, block, blocks }`, where `block` is the name `host.block` gives the edited block in that version and `blocks` is empty. When the save does not land, the host SHALL show the reason as the editor does for any save and SHALL NOT call the callback.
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
- **THEN** the callback runs once with a name from the version whose block reads `Call Ann`, the editor is closed, and the Neovim buffer holds `Call Ann today`, unsaved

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
