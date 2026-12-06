## Context

In Logseq 0.10.15, [`go-to-next-journal!` and `go-to-prev-journal!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/journal.cljs#L34-L46) take the date of the page on screen when it is a journal, or today otherwise, add or subtract one day, and open that day's journal page. The [shortcut configuration](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L463-L467) binds them to `g n` and `g p`. The day opens whether or not a journal exists for it.

`lsg.openJournal` takes one string: `today`, `tomorrow`, `yesterday` or a date. It knows nothing about the document on screen. The index names a journal's file from its date with `journal_file_path`, and `journal_identity` reads the date back from a file's name.

## Goals / Non-Goals

**Goals:**

- `]j` and `[j` in Neovim step through journals one day at a time, as `g n` and `g p` do in Logseq, with the guide's configuration and nothing more.

**Non-Goals:**

- Skipping to the next day that has a journal file, which a reader of a sparse garden might prefer to Logseq's one-day steps.

## Decisions

### Pass the document's URI as a second argument

`next` and `previous` read a second argument, the URI of the document on screen. The editor knows which buffer is current, and the server knows nothing of it otherwise. The guide's configuration passes the URI for every word, and the server reads it only for `next` and `previous`, so one function serves `:LsgJournal` and both keys.

### Read the date from the path

`GardenIndex::journal_date_of` reads the date from a path in `journals/` whose file name is a date in `:journal/file-name-format`. A journal that `]j` just opened has no file and no document in the index, and its path still names its day, so the next `]j` counts from it. A journal whose `title::` renames it keeps the date of its file name, as Logseq's journal day does.

### Use `]j` and `[j`

LazyVim binds `]` and `[` with a letter for next and previous, such as `]d` for the next diagnostic, and binds neither `]j` nor `[j`. The `j` stands for journal and matches the `<leader>j` group in codekiln's dotfiles. Logseq's `g n` would replace Vim's `gn`, which selects the next search match.

## What Neovim showed

In headless Neovim 0.12 with the guide's configuration and a release build of this branch, on 2026-12-06 in the fixture garden, `mise run lsp:nvim-check` ran `:LsgJournal 2026-01-04`, which has no file, then `]j` opened `journals/2026_01_05.md`, and `[j` three times opened `journals/2026_01_04.md`, `journals/2026_01_03.md` and `journals/2026_01_02.md`.

On the encode garden, 50 runs of `lsg.openJournal` with `previous` from `journals/2026_11_10.md` took 0.04 ms at the median and 0.12 ms at the 95th percentile.

## Risks / Trade-offs

- [A client that leaves out the URI counts from today] → That matches Logseq on a page that is not a journal, and the guide's configuration always passes it.

## Open Questions

None.
