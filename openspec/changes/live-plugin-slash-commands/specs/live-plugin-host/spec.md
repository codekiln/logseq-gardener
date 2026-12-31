## ADDED Requirements

### Requirement: A plugin's slash commands

In the live web view, the host SHALL provide `host.registerSlashCommand(label, callback)`, which adds a command named `label` to the block editor's `/` menu, as Logseq 0.10.15's `registerSlashCommand` does with a callback ([`LSPlugin.user.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L286-L299)), and returns a function that removes the command. The menu SHALL list the plugins' commands after `lsg`'s own, in the order they were registered among equal matches, and SHALL keep only those whose label matches the text typed after the `/`, ranked as `lsg` ranks its own `/` commands. Where `lsg` opens no `/` menu, such as after a `/` inside a URL or in the `<` menu, the plugins' commands SHALL stay out too. A label that is empty or not a string, or a callback that is not a function, SHALL register nothing and return a function that does nothing.

When the person picks a plugin's command, the editor SHALL remove the typed `/` and the text after it, as Logseq's `editor/clear-current-slash` step does, save the block's text as leaving the editor does, and close. Once the page shows the saved text, the host SHALL call the callback once with `{ block }`, where `block` is the name `host.block` gives the edited block in that version, as Logseq calls the callback with the edited block's uuid ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L499-L500)). When the save does not land, the host SHALL show the reason as the editor does for any save and SHALL NOT call the callback. An error the callback throws SHALL be logged under the plugin's id and SHALL leave the editor and other plugins working. The host SHALL remove a plugin's commands when the reader leaves the page, and when the plugin's `setup` throws. Logseq's other form, a list of editor steps in place of a callback, is out of this version: a non-function second argument registers nothing.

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
