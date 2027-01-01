## ADDED Requirements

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
