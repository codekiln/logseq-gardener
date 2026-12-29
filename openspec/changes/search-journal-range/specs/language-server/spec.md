## ADDED Requirements

### Requirement: `lsg.journalFiles` lists the journal files of a range of dates

The server SHALL list `lsg.journalFiles` among its commands. A client runs the command with either a `range` or a `textDocument`. A `range` SHALL be a year written `yyyy`, a month written `yyyy-MM`, a day written `yyyy-MM-dd`, or two of these joined by `..`, which runs from the first day of the first through the last day of the second; spaces around the range and around `..` SHALL be ignored. With a `textDocument` that holds a journal, the range SHALL be the journal's month; with `up` 1, its year; and with `up` 2 or more, every journal. The answer's `name` SHALL be `journals` followed by the range, written as the client wrote it without the spaces around it, or as the month or year of the journal, or `journals` alone for every journal. The answer's `files` SHALL be the URIs of the journal files whose date is in the range, newest first, each once. A range that is not one of these forms, a day that is not a real date, a range whose end comes before its start, a document that is not a journal, or a missing argument SHALL get null. Logseq 0.10.15 cannot limit its search to dates: its search filters are commands, pages, whiteboards, blocks, files, recents and the current page ([`cmdk.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs)).

`lsg.journalFiles` SHALL handle each kind of page Logseq knows as follows. A journal with a file in the range adds its file, whatever the garden's `:journal/file-name-format` names it. A journal that only a link names, with no file, has no text to search and adds nothing. A page that is not a journal, whether it has a file, is only linked, tagged or named by a property value, is an alias or a namespace parent, adds nothing, even when its title looks like a date. Letter case does not apply, because a range holds only digits, `-` and `..`. A journal hidden by `:hidden` in `logseq/config.edn` is outside the index and adds nothing; a journal with `public:: false` is shown in Logseq's app and adds its file. The pages Logseq makes for property keys and the built-in pages, such as `TODO` and `Contents`, are not journals and add nothing.

#### Scenario: A month

- **WHEN** a garden holds `journals/2026_11_30.md`, `journals/2026_12_01.md`, `journals/2026_12_28.md` and `journals/2027_01_01.md`, and a client runs `lsg.journalFiles` with `{ "range": "2026-12" }`
- **THEN** the answer's `name` is `journals 2026-12` and its `files` are `journals/2026_12_28.md` then `journals/2026_12_01.md`

#### Scenario: A year, a day and a span

- **WHEN** a client runs `lsg.journalFiles` in that garden with `{ "range": "2026" }`, then `{ "range": "2026-12-01" }`, then `{ "range": "2026-11-30 .. 2026-12-01" }`
- **THEN** the first answer lists the three journals of 2026, the second `journals/2026_12_01.md` alone, and the third `journals/2026_12_01.md` then `journals/2026_11_30.md`

#### Scenario: A journal's month, year and every journal

- **WHEN** a client runs `lsg.journalFiles` with the text document `journals/2026_12_01.md`, with `up` 0, then 1, then 2
- **THEN** the answers are named `journals 2026-12`, `journals 2026` and `journals`, and list the journals of December 2026, of 2026, and all four

#### Scenario: A garden's own file names

- **WHEN** the garden sets `:journal/file-name-format "yyyy-MM-dd"`, holds `journals/2026-12-28.md`, and a client runs `lsg.journalFiles` with `{ "range": "2026-12" }`
- **THEN** the answer's `files` hold `journals/2026-12-28.md`

#### Scenario: What is not a range

- **WHEN** a client runs `lsg.journalFiles` with `{ "range": "Fruit" }`, `{ "range": "2026-02-30" }`, `{ "range": "2026-12..2026-11" }`, or the text document of a page that is not a journal
- **THEN** each answer is null

#### Scenario: A page titled like a date

- **WHEN** `pages/2026-12-05.md` is a page, not a journal, and a client runs `lsg.journalFiles` with `{ "range": "2026-12" }`
- **THEN** the answer's `files` leave out `pages/2026-12-05.md`
