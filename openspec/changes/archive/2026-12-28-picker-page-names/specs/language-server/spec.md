## ADDED Requirements

### Requirement: Answer the page titles command

`workspace/executeCommand` with `lsg.pageTitles` and no argument SHALL answer with `titles`, an object that maps the URI of each page and journal file of the garden to its title: the title Logseq 0.10.15 shows, from the leading `title::` or the name the file name encodes, and for a journal its date in the garden's `:journal/page-title-format`. A file with no title, such as a journal whose file name is not a date, SHALL be left out. An open document's unsaved `title::` SHALL count. The command SHALL write nothing.

#### Scenario: Pages and journals by title

- **WHEN** a garden with `:journal/page-title-format "yyyy-MM-dd EEE"` holds `pages/Fruit___Citrus___Lemon.md`, `pages/lemon-notes.md` with `title:: Fruit/Citrus/Lemon Notes` and `alias:: Zitrone`, `pages/apple.md`, `journals/2026_12_22.md` and `journals/scratch.md`, and the client runs `lsg.pageTitles`
- **THEN** the answer maps the files to `Fruit/Citrus/Lemon`, `Fruit/Citrus/Lemon Notes`, `apple` and `2026-12-22 Tue`, and holds no entry for `journals/scratch.md` and none for the alias

#### Scenario: An unsaved title

- **WHEN** the client opens `pages/lemon-notes.md` with the text `title:: Lemon Diary` and runs `lsg.pageTitles`
- **THEN** the answer maps the file to `Lemon Diary`
