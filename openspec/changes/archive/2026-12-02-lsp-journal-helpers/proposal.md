## Why

Writing a link to today's journal in Neovim means looking up the date first: `[[` completion in `lsg lsp` offers a journal only when the typed text spells a date. Logseq has `/today`, `/tomorrow` and `/yesterday` for this, and a shortcut that opens a day's journal. [Issue #681 — Complete today, tomorrow and yesterday to a journal and open a day's journal from lsg lsp](https://github.com/codekiln/logseq-gardener/issues/681) brings both to the editor; [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) lists them as "Journal helpers".

## What Changes

- After `[[`, `#` and in a `tags::` value, typed text of three or more characters that starts `today`, `tomorrow` or `yesterday` offers that day's journal title first, whether or not the journal has a file.
- The index takes today's date from its caller. `lsg lsp` reads the local date of the computer it runs on.
- The completion item for a day shows the word as its `detail`.
- A new command, `lsg.openJournal`, takes `today`, `tomorrow`, `yesterday` or a date, answers with the journal's file, or the file Logseq would create, and asks the editor to show it with `window/showDocument`.
- `lsg/How To/Edit a Garden in Neovim` gains a `:LsgJournal` user command, and `mise run lsp:nvim-check` runs it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: page name candidates include the journal of a day named by its word, and the index says where a date's journal is.
- `language-server`: completion passes the local date and marks a day's item, the server runs `lsg.openJournal`, and the Neovim check covers it.

## Impact

- `crates/logseq-gardener-sdk/src/index/completion.rs` gains `RelativeDay`, and `GardenIndex::completions_in` takes today's date. `index/definition.rs` gains `journal_title` and `journal_destination`.
- `crates/logseq-gardener-lsp` gains `clock.rs`, and `features/commands.rs` answers a second command.
- One new direct dependency on Unix, `libc`, which the lock file already holds through `notify`. Windows uses `GetLocalTime` from `kernel32`, which every Windows program links.
- `[[today` answers in about 21 ms on the encode garden, the same as other page name completion.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
