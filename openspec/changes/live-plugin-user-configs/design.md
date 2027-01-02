## Decision

`host.getUserConfigs()` and `host.getCurrentGraph()` each ask `GET /_lsg/live/configs`, which reads `logseq/config.edn` on every call and answers with the settings and the graph. The browser adds the two values `lsg` keeps no setting for: the theme the view draws and the browser's language. `path` holds the garden's full folder, because the live view answers only on the computer it runs on.

## Context

Logseq 0.10.15's `get_user_configs` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L95-L110)) answers these keys, in camel case, from the functions in [state.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs):

| Key | Logseq's source | Default |
| --- | --- | --- |
| `preferredLanguage` | the app's language setting | |
| `preferredThemeMode` | the app's theme, `light` or `dark` | |
| `preferredFormat` | `:preferred-format`, in lower case | `markdown` |
| `preferredWorkflow` | `:preferred-workflow`: `now` when its name holds `now` or `NOW`, else `todo` | `now` |
| `preferredTodo` | `LATER` for the `now` workflow, `TODO` for `todo` | `LATER` |
| `preferredDateFormat` | `:journal/page-title-format`, or the older `:date-formatter` | `MMM do, yyyy` |
| `preferredStartOfWeek` | `:start-of-week` | `6` |
| `currentGraph` | the graph's address, `logseq_local_` and its folder | |
| `showBrackets` | `:ui/show-brackets?`, unless `false` | `true` |
| `enabledJournals` | `:feature/enable-journals?`, unless `false` | `true` |
| `enabledFlashcards` | `:feature/enable-flashcards?`, unless `false` | `true` |
| `me` | the app's signed-in user state | `nil` |

`get_current_graph` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L147-L153)) answers `{ url, name, path }`: the address, its last path part, and the folder, which `get-repo-dir` takes from the address by removing `logseq_local_`.

`lsg` already reads the workflow, the date format, the brackets, journals and flashcards switches in `GardenSettings`, with Logseq's defaults. It doesn't read `:preferred-format` or `:start-of-week`.

## Goals / Non-Goals

**Goals:**

- A plugin reads the same settings in the live view as in Logseq, for the same `logseq/config.edn`.
- A setting changed in `logseq/config.edn` shows in the next call, as in Logseq.

**Non-Goals:**

- `getCurrentGraphConfigs`, `getCurrentGraphFavorites` and the other graph calls. They can use the same route later.
- The older `:date-formatter` key. `lsg` reads journal titles only from `:journal/page-title-format` everywhere, so the live view answers the format the rest of `lsg` uses. [Issue #2591](https://github.com/codekiln/logseq-gardener/issues/2591) tracks reading the older key in every part of `lsg`.
- `me`. `lsg` has no signed-in user, so `me` is `null`, as in a Logseq that has none.

## Decisions

- **Read the file on every call.** `config.edn` is small, and reading it on the connection's thread keeps the answer current without a message to the language server's main loop. Alternative: keep the settings in the live view's page metadata. A change to the file would then show only after a new page.
- **Reuse `GardenSettings`.** The route answers each value from `GardenSettings::read`, so a plugin sees the same workflow and date format that `lsg lsp` uses for `<localleader>t` and journal titles. `:preferred-format` and `:start-of-week` join `GardenSettings` with Logseq's defaults.
- **The browser answers the theme and the language.** `lsg` keeps neither setting. The theme is the one `lsg-theme.js` draws, `light` or `dark`, and the language is `navigator.language`.
- **`path` holds the full folder.** The live view listens on `127.0.0.1` and answers only requests with its token, so the folder never leaves the computer. A plugin that writes a file path, such as a link to an asset, needs it. Alternative: answer only the folder's name. That breaks plugins that build paths as Logseq gives them.
- **Add the calls through `extend`.** The live host module's `extend` adds them to each plugin's host, so the site's host module, which every published site with a plugin loads, doesn't grow. `mise run parity:budgets` caps that module at 4,000 bytes gzipped, and listing the calls there went over it.
- **One route for both calls.** Both calls read the same file, so one answer holds both, and a plugin that calls both makes two small requests.

## Risks / Trade-offs

- [A plugin reads `:start-of-week` as any value the file holds] → Logseq answers the value as it is; `lsg` answers an integer from 0 to 6 and `6` for anything else, since a plugin expects a day number.
