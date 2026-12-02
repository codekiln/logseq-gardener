## Context

`GardenIndex::page_candidates` already offers a journal that has no file when the typed text spells a date: it formats the date in `:journal/page-title-format`, ranks that name first and gives the item the typed text as its filter text, so a client keeps the item while its label reads differently. `GardenIndex::destinations` already leads a journal title to the journal's file, or to the path Logseq would create.

These facts shape the design:

- Logseq's `/today`, `/tomorrow` and `/yesterday` insert a link to the journal of the local date ([`commands.cljs` line 249 in Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L249), [`date.cljs` line 108](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/date.cljs#L108)). Its `g t` shortcut opens tomorrow's journal ([`shortcut/config.cljs` line 460](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L460)).
- Rust's standard library gives the time in UTC and no local date. At 21:00 in New York the UTC date is already tomorrow.
- The SDK holds every garden query and no clock, so its answers depend only on its arguments.
- `window/showDocument` lets a server ask the editor to open a file. Neovim 0.11 supports it and says so in `window.showDocument.support`.

## Goals / Non-Goals

**Goals:**

- Link today's, tomorrow's and yesterday's journal from `[[` without knowing the date.
- Open a day's journal with one editor command, also when it has no file.
- Keep page name completion within the epic's 100 ms target on the encode garden.

**Non-Goals:**

- A key for the command in codekiln's Neovim configuration. It belongs in codekiln/dotfiles and follows once a release holds the command.
- Words for other days, such as `next friday`, which Logseq's date picker reads.

## Decisions

### The caller tells the index what day it is

`GardenIndex::completions_in` takes `today: Option<JournalDate>`. With a date, a page name context whose typed text starts a day's word offers that day's journal. `GardenIndex::completions` passes none, so a caller without a clock gets the candidates it got before. Unit tests pass a fixed date.

### Three typed characters name a day

`RelativeDay::typed` matches typed text of at least three characters that the word starts with, in any letter case. `tod`, `tom` and `yes` each start one word, so at most one day matches. With two characters, `[[to` would put two journals ahead of every page that starts with `to`.

### The day's journal ranks first and keeps the typed text as its filter

The candidate reuses the path of a journal offered for a typed date: the journal's title in the garden's format, in the first rank group, with the typed text as `filter`. A new `Candidate::day` field says which day it was offered for, and the server shows the word as the item's `detail`, so the person sees which of the dates is today.

### The server reads the local date from the operating system

`clock::today` in the server crate calls `localtime_r` through `libc` on Unix and `GetLocalTime` on Windows, and falls back to the UTC date when the system gives no local date. `libc` is already in the lock file through `notify`, and `GetLocalTime` is in `kernel32`, so the change downloads no new crate. The two calls are the server's only `unsafe` code, and each sits in one function with its safety reason.

### One command opens a journal by word or by date

`lsg.openJournal` takes one optional string: `today`, `tomorrow`, `yesterday`, or a date in a format Logseq reads, through `journals::parse_journal_reference`. Without an argument it means `today`. The server answers with `uri`, `title` and `exists`, and sends `window/showDocument` with `takeFocus: true` when the client supports it. A client that supports no `window/showDocument` opens the `uri` from the answer.

### The index says where a date's journal is

`GardenIndex::journal_destination` formats the date as the journal's title and follows it with `destinations`, so a journal that renamed itself with `title::` and a journal without a file both resolve as go to definition resolves them.

## Risks / Trade-offs

- [The server's clock and Logseq's clock can differ, for example when the server runs in a container set to UTC] → The item's label shows the date before the person picks it.
- [A page named `Today`] → The journal ranks first and the page second.
- [`unsafe` in the server crate] → Two calls into the operating system, each checked for a null or out-of-range result before the date is built.

## Resolved Questions

### 1 - Should `[[today` insert the word or the date?

The date. Logseq's `/today` inserts `[[<journal title>]]`, and a link that reads `[[today]]` would lead to a page named `today`.

### 2 - Should the day follow the local date or UTC?

The local date. Logseq's `date/today` formats the local date, and a journal written in the evening belongs to that evening's date.

### 3 - How does the server get the local date without a date crate?

Through `localtime_r` on Unix and `GetLocalTime` on Windows. A date crate such as `chrono` or `jiff` would add several packages to the build and to the license notices for one call on each platform.

## Open Questions

None.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
