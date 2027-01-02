## ADDED Requirements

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
