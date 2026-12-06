## Context

Since [PR #977 — fill today's new journal with the default journal template](https://github.com/codekiln/logseq-gardener/pull/977), `lsg.openJournal` on today sends an edit that writes the template that `:default-templates {:journals …}` names, while today's journal has no file or holds only white space. The code action `Create the journal <title>` from `code_actions.rs` creates a journal's file holding `-`, the text it writes for any new page.

In Logseq 0.10.15, [`page-blocks-cp`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L167-L175) sends `:journal/insert-template` each time it shows a journal whose date is today or later, and [`:journal/insert-template`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L723-L731) inserts the template while the page is empty. A link such as `[[Dec 7th, 2026]]` gives Logseq the page, so following it on a later day shows the journal with the template's blocks. PR #977's design said Logseq writes the template only into today's journal; that reading missed `page-blocks-cp`.

## Goals / Non-Goals

**Goals:**

- `:LsgJournal tomorrow` and the code action on a link to a journal of today or later give the journal Logseq would show, with no change to codekiln's configuration.

**Non-Goals:**

- Writing the template when a person opens a journal file without the command or the code action, such as with `:edit`, for the reason PR #977's design gives.
- Writing the template into a journal of an earlier day, which Logseq shows empty.

## Decisions

### Compare the journal's date with today where the server runs

Both places compare the journal's date with the local date the server reads, as `[[today` completion does. Logseq compares with the date of the computer it runs on.

### Carry the journal's date in a new page's entry

`NewPage` holds `journal: Option<JournalDate>` in place of `journal: bool`, so the code action can ask the index for the template of that day without parsing the title again.

### Write the template in the code action's edit

The action's edit keeps its two changes: the `create` with `ignoreIfExists`, and the text edit at the start of the file. Only the inserted text changes, from `-` to the template's lines. The action's title stays `Create the journal <title>`, since the person asked for the journal and Logseq would show it with the template.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on 2026-12-06 in a copy of the fixture garden whose `logseq/config.edn` sets `:default-templates {:journals "Daily"}` and whose `pages/Plans.md` reads `- Plan [[2999-01-04]] after [[2026-01-04]]`:

- The code action on `[[2999-01-04]]`, `Create the journal Jan 4th, 2999`, opened `journals/2999_01_04.md` reading `- Notes for [[Jan 4th, 2999]]` and `- Tasks`, unsaved, with no file on disk.
- The code action on `[[2026-01-04]]` opened `journals/2026_01_04.md` reading `-`.
- `:LsgJournal tomorrow` opened `journals/2026_12_07.md` reading `- Notes for [[Dec 7th, 2026]]` and `- Tasks`, and `:LsgJournal yesterday` opened an empty journal.

On the encode garden, with the setting changed in a copy of its `logseq/config.edn` and the template in an unsaved buffer, 50 code action requests on a link to a later day's journal took 0.25 ms at the median and 0.72 ms at the 95th percentile, and on an earlier day's journal 0.05 ms and 0.06 ms.

## Risks / Trade-offs

- [A code action built on the evening of one day and applied after midnight writes the template by the earlier date] → The difference lasts one day and matches what Logseq would have shown when the action was offered.
- [Each code action request on a journal link now builds the template's lines] → The lines are built only for a journal link of today or later in a garden with the setting, which `lsg.openJournal` already does on each call.

## Resolved Questions

### 1 - Does `<% today %>` in a later day's template name that day?

No. In Logseq it names the day the template is written, and `lsg lsp` fills it the same way. `<% current page %>` names the journal.

## Open Questions

None.
