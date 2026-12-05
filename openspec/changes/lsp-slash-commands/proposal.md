## Why

In Logseq, typing `/` opens a menu of commands, and many of them only write text: `/Today` links today's journal, `/Underline` writes `<ins></ins>` and `/Query` writes `{{query }}`, each with the cursor where the next text goes. In Neovim a `/` offers nothing, so each of these is typed by hand, and today's journal title has to be spelled in the garden's format. [Issue #920 — Complete Logseq's / commands, such as /Today and /Underline, in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/920) scopes this change.

## What Changes

- `textDocument/completion` after a `/` that starts the text of a line or follows white space, followed by letters, offers Logseq's `/` commands that write text, filtered by the letters as Logseq's search filters them.
- A chosen command replaces the `/` and the letters with its text: `[[]]`, `{{embed [[]]}}`, `(())`, `{{embed (())}}`, `<ins></ins>`, `{{query }}`, `{{function }}`, `@@html: @@`, `{{video }}` or `{{tweet }}`, with the cursor where Logseq puts it when the client takes snippets.
- `Today`, `Tomorrow` and `Yesterday` write a link to that day's journal in the garden's title format, by the local date, and `Current time` writes the local time as `HH:MM`.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention the `/` commands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion of `/` commands.

## Impact

- `crates/logseq-gardener-sdk/src/index/completion.rs`: `CompletionKind::SlashCommand`, read by `completion_context`, and `GardenIndex::completions_in`, which takes the local time in place of the local date.
- `crates/logseq-gardener-sdk/src/index/slash_commands.rs`: the commands and the text they write.
- `crates/logseq-gardener-sdk/src/index/block_commands.rs`: the fuzzy ranking both command lists share.
- `crates/logseq-gardener-lsp/src/features/completion.rs`: passes the local time and answers `/` command items as snippets.
- No new dependencies, and no change in codekiln's Neovim configuration: `/` is already a trigger character, for asset paths.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`commands-map` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L218-L310)
- [`->inline` and `embed-page` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L96-L115)
- [`get-current-time` in Logseq 0.10.15's `date.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/date.cljs#L134-L142)
