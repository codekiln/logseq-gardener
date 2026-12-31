## Context

Logseq 0.10.15 runs [`create-today-journal!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L823-L850) when the Journals view opens. It acts on today's journal only. When the page has no blocks and its file is missing or blank, it creates the page without a first block and inserts the default journal template, so the file holds the template from the start. A past journal never gets the template, whatever its file holds.

`lsg.openJournal` (`\jj`) already writes the template into today's or a later day's journal when it has no file or only white space, through `GardenIndex::journal_template` and `write_journal_template`. `lsg.recentJournals` sends each journal's `text` and no template, so the Journals view has nothing to show.

## Goals / Non-Goals

**Goals:**

- Today's journal in the Journals view shows the template's blocks when Logseq would create it with them, and `:w` saves them.
- One copy of the rule for when a journal gets the template, and one copy of the template text, shared by `\jj` and the view.
- The template text stays in the server, per `.claude/rules/logseq-to-lazyvim.md`, so every editor gets the same blocks.

**Non-Goals:**

- Writing today's file as soon as the view opens. Logseq does, but in Neovim a file changes only when the person saves, as for `\jj`, whose template edit stays in the buffer until `:w`.
- A template for a past journal, which Logseq never gives one.

## Decisions

- **The server sends the template; the client draws it.** Each journal in the answer of `lsg.recentJournals` gets `template`: `{name, text}` for today's journal when it needs one, `null` otherwise. The alternative, a second request from the view to `lsg.openJournal`, would open today's buffer and send an edit for it, a side effect the view should not have.
- **One check for "this journal gets the template".** A new SDK method, `GardenIndex::new_journal_template(date, today, text, now)`, answers the template when `date` is today or later and `text` is missing or white space, and `None` otherwise. `write_journal_template` and `recent_journals` both call it. The view only ever holds today and earlier days, so a past journal gets `null` from the same rule `\jj` follows.
- **`:w` saves the template even when the person changed nothing.** The template stands for the file Logseq would already have written, so the view treats it as an edit: `:w` saves today's journal with the template, and with whatever the person changed in it. When the person deletes every line of the template from a journal with no file, `:w` writes no file, as for an empty `-` now.
- **An older server keeps the view as it is.** A journal without the `template` field draws as `-`, as before.

## Risks / Trade-offs

- [`:w` for an edit to another journal also creates today's file with the template] → Logseq creates that file when the view opens, so the result matches what the person would have in Logseq.
- [The template's `<% time %>` is read when the view draws, not when the person saves] → Logseq reads it when it creates the journal as the view opens, which is the same moment.
