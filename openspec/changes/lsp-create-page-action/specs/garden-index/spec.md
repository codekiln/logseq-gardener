## ADDED Requirements

### Requirement: Pages without a file in a range

For a range of one document, the index SHALL list the pages without a file that the range names, in source order: for each, the name as written, the file Logseq would create and whether the page is a journal. A page link, tag, page embed or page name in a property value SHALL name a page when it touches the range, also at the range's ends.

#### Scenario: A link, a tag, an embed and a property value

- **WHEN** a document holds `tags:: [[Fruit]], sweet`, `[[Fruit/Quince]]`, `#[[Not Yet]]` and `{{embed [[Plum]]}}`, the page `Fruit` has a file, the others have none, and the range is the whole document
- **THEN** the list holds `sweet` with `pages/sweet.md`, `Fruit/Quince` with `pages/Fruit___Quince.md`, `Not Yet` with `pages/Not Yet.md` and `Plum` with `pages/Plum.md`

#### Scenario: A cursor after the link

- **WHEN** the range is empty and sits right after the last bracket of `#[[Not Yet]]`
- **THEN** the list holds `Not Yet`

### Requirement: Journals and repeated names among pages without a file

In the list of pages without a file, a name that spells a date SHALL be a journal under its title in `:journal/page-title-format`, with the file of that day's journal. A page named several times, also in different letter case, SHALL be listed once, under the name written first.

#### Scenario: A date

- **WHEN** the range holds `[[2026-01-04]]`, no journal of that day has a file and the title format is `MMM do, yyyy`
- **THEN** the list holds the journal `Jan 4th, 2026` with `journals/2026_01_04.md`

#### Scenario: The same page in another letter case

- **WHEN** the range holds `[[Fruit/Quince]]` and then `[[fruit/quince]]`
- **THEN** the list holds one entry, named `Fruit/Quince`

### Requirement: Pages left out of the list

The index SHALL leave out a page that has a file, a name that several files answer to, a name that makes no file name, and a page for which the index holds a document at the file Logseq would create. An empty file and an empty buffer are no document.

#### Scenario: A file with another title

- **WHEN** `pages/Kept.md` holds `title:: Other` and the range holds `[[Kept]]`
- **THEN** the list is empty

#### Scenario: A buffer with one empty bullet

- **WHEN** an unsaved buffer at `pages/Plum.md` holds `-` and the range holds `{{embed [[Plum]]}}`
- **THEN** the page `Plum` has the file `pages/Plum.md` and the list is empty

#### Scenario: An empty buffer

- **WHEN** an unsaved buffer at `pages/Plum.md` is empty and the range holds `{{embed [[Plum]]}}`
- **THEN** the list holds `Plum`
