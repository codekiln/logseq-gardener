**Decision:** `live.js` draws the settings form, as it draws the notices, the palette and the export dialog, and `host.mjs` gives it each plugin's schema, settings, a save of one key and a change listener through `window.logseqGardenerLiveHost`. The form matches Logseq 0.10.15's panel item by item, saves a text box's text as text, and shows a description as plain text.

## Context

Logseq 0.10.15's `settings-container` draws one row for each schema item ([`plugins_settings.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins_settings.cljs#L28-L141)). Each row but a heading starts with the item's `key` in code, a caret and its `title`. A `string` or `number` item gets an input whose type is `inputAs` or the item's type, with `string` as `text`, and a `textarea` when `inputAs` is `textarea`; its change saves the box's text after a second without typing. A `boolean` item gets a checkbox, an `enum` item a select, or radio buttons or checkboxes when `enumPicker` says so, an `object` item a link that opens the file in another app, and a `heading` item its title and description. Any other type shows `#Not Handled#<key>`, and a plugin with no schema shows "No Settings Schema!". Each change calls the plugin settings' `set`, which replaces the one key and saves the file. `showSettingsUI` opens the panel for the plugin, and `hideSettingsUI` closes it.

The live host module keeps each plugin's settings record, with its schema, the settings it reads and its listeners, from [Issue #2447](https://github.com/codekiln/logseq-gardener/issues/2447). `live.js` owns the view's dialogs and the notice stack from [Issue #2489](https://github.com/codekiln/logseq-gardener/issues/2489).

## Goals / Non-Goals

**Goals:**

- A person changes any setting a plugin's schema describes without opening the settings file.
- A Logseq plugin that calls `showSettingsUI` or `hideSettingsUI` ports unchanged.

**Non-Goals:**

- Drawing a description's Markdown. Logseq draws it as HTML; the form shows its text.
- Logseq's list of plugins beside the form. The palette lists a Settings command for each plugin instead.
- Opening the settings file in another app, which a browser can't do.
- The published host, whose plugins have no settings.

## Decisions

### live.js draws the form

The form is a dialog, like the export dialog, and shares its keys: Escape closes it, Tab stays inside it, and the page's keys wait while it has the focus. So `live.js` draws it and puts `showSettings(id)` and `hideSettings(id)` on `window.logseqGardenerLive`, where the host module's `host.showSettingsUI` and `host.hideSettingsUI` call them. The host module offers `settingsForm(id)` and `settingsPlugins()` on `window.logseqGardenerLiveHost`, as it offers the palette's plugin commands.

Alternative considered: the host module draws the form. Rejected because it would repeat the dialog's key handling and styles that `live.js` and `live.css` already hold.

### A save sets one key

The form saves `{ [key]: value }` through the host's `updateSettings`, so the file, `host.settings`, `onSettingsChanged` and other tabs see the change as they see any update. Values from the form are text, booleans and lists, which replace the old value in the merge, so the save sets the key as Logseq's `set` does.

### A text box saves text

Logseq saves the text a box holds, so a `number` item's value is a string such as `"5"` once a person edits it. The form does the same, because a Logseq plugin already handles the text Logseq saves, and a number here would change what the plugin reads. A text box waits a second after the last keystroke, as Logseq's does, and the form sends any waiting save when it closes.

### A description is text

Logseq turns a description's Markdown into HTML and cleans it with DOMPurify. The live view has neither in the browser, and a description's words still help a person as text, with its line breaks. [Issue #2505](https://github.com/codekiln/logseq-gardener/issues/2505) tracks drawing the Markdown.

### An object shows its value and its file

Logseq's object row links to the file, which opens in another app. A browser can't open it, so the row shows the value as indented JSON and names `~/.logseq/settings/<plugin id>.json`, and the form names the file at the top where Logseq has its Edit settings.json link.

### The palette opens the form

Logseq reaches the panel from its plugins page. The live view has no plugins page, so the palette lists "Settings: <plugin id>" for each plugin with a schema, as [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md) maps a dialog to a command a person can search for. A manifest has no display name, so the command uses the id.

### hideSettingsUI closes only the plugin's own form

Logseq's panel shows one plugin at a time. `hideSettingsUI` closes the form when it shows the calling plugin's settings, so one plugin can't close a form the person opened for another.

### Logseq parity rule

Settings name no page, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [A plugin written for numbers reads `"5"` after an edit.] → Logseq gives it the same text, so a plugin that works in Logseq works here.
- [A save that fails leaves the form showing the new value.] → An error notice names the key and the file, and the form shows the file's value again once it changes.

## Migration Plan

No migration. The host API stays at version `1`; a plugin that doesn't call the new members works as before.
