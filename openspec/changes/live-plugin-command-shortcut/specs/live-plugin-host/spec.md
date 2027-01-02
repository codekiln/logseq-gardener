## ADDED Requirements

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
