## Context

Since [PR #682 — complete today, tomorrow and yesterday to a journal and open a day's journal](https://github.com/codekiln/logseq-gardener/pull/682), `lsg.openJournal` asks the client to show a day's journal, also when it has no file, and writes nothing. Since [PR #972](https://github.com/codekiln/logseq-gardener/pull/972), `templates.rs` finds the garden's templates and writes a template's lines with its dynamic variables filled in.

In Logseq 0.10.15, [`get-default-journal-template`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L427-L431) reads `:default-templates {:journals …}` and trims it, and a blank name counts as none. [`create-today-journal!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L825-L851) creates today's journal when its page is empty and its file is missing or blank, then [`:journal/insert-template`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L723-L731) inserts the template with `insert-template!`, the code `/Template` runs. [`get-template-by-name`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1445-L1458) matches the `template::` value exactly.

## Goals / Non-Goals

**Goals:**

- `:LsgJournal` in Neovim opens today's new journal with the blocks Logseq would write, with no change to codekiln's configuration.

**Non-Goals:**

- Writing a template into another day's journal, which Logseq creates empty.
- Writing the template when a person opens today's journal file without the command, such as with `:edit`.
- `:default-templates` keys other than `:journals`.

## Decisions

### Write the template only from the journal command

The server learns that a person wants today's journal only from `lsg.openJournal`. Opening a file with `:edit` or by a link reaches the server as `textDocument/didOpen`, after the buffer exists, and an edit sent then would change a buffer the person did not ask to fill.

### Send the edit, and leave the saving to the client

The server writes no file itself. It sends one `workspace/applyEdit` that creates the file with `ignoreIfExists` when it is missing and replaces the journal's text with the template's lines, then `window/showDocument`. Neovim 0.12 applies a `create` with `ignoreIfExists` to a buffer and writes the file on `:w`, so a journal opened and left alone leaves no file behind, as before. An open buffer's edit carries its version.

### Look the template up by its exact name

Logseq's lookup compares the `template::` value with the setting as written, so `Daily` does not find `template:: daily`. The server does the same.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration, a release build of this branch, on 2026-12-06 in a copy of the fixture garden whose `logseq/config.edn` sets `:default-templates {:journals "Daily"}` and whose `pages/Templates.md` holds `Daily` with `template-including-parent:: false`:

- `:LsgJournal` opened `journals/2026_12_06.md` reading `- Morning at 13:23 on [[Dec 6th, 2026]]` and `- TODO Plan the day`, marked modified, with no file on disk.
- `:LsgJournal tomorrow` then opened `journals/2026_12_07.md` empty.

On the encode garden, with the setting changed in a copy of its `logseq/config.edn` and the template in an unsaved buffer, 50 runs of `lsg.openJournal` with `today` took 0.25 ms at the median and 2.01 ms at the 95th percentile while today's journal had text, and 0.21 ms and 0.46 ms with today's journal open as an empty buffer, which sends the edit.

## Risks / Trade-offs

- [The server reads the journal's file from disk when no buffer is open, after the index reads it] → The read is of one file and happens only for today with the setting present.
- [A client without `documentChanges` support receives a `create` it cannot apply] → Code actions that create pages already send the same operation, and Neovim supports it.

## Resolved Questions

### 1 - Should tomorrow's journal get the template too?

No. Logseq writes the template only into today's journal, and `<% today %>` in the template would name today, not the journal's day.

## Open Questions

None.
