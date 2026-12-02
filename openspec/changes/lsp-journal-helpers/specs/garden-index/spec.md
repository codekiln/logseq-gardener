## MODIFIED Requirements

### Requirement: Page name candidates

For a page link or a tag, the index SHALL offer the title of every page and journal, every alias as its page writes it, and every namespace parent of a title, including a parent that has no file. A journal's title is its date in the garden's `:journal/page-title-format`. When the typed text spells a date in a format Logseq accepts, the index SHALL also offer that date's journal title, whether or not the journal has a file. When the caller gives today's date and the typed text holds at least three characters that start `today`, `tomorrow` or `yesterday`, without regard to letter case, the index SHALL offer the journal title of that day ahead of every other name, whether or not the journal has a file, and SHALL say which day the candidate is for. When the typed text holds a `/`, the index SHALL offer first the pages one level beneath the namespace written before the last `/`.

The index SHALL rank candidates in groups: a name equal to the typed text, then a name that starts with the typed text, then the other names. It SHALL order each group with Logseq's fuzzy page score, comparing without regard to letter case, and SHALL leave out a candidate that scores zero. An alias candidate SHALL name the page it belongs to and SHALL insert the alias.

A candidate's inserted text SHALL be the name followed by `]]` for a page link. For a tag it SHALL be the name when Logseq reads `#name` as that one tag, and `[[name]]` otherwise.

#### Scenario: A title and an alias

- **WHEN** the typed text after `[[` is `pom` in the fixture garden
- **THEN** the candidates include `Pomme`, an alias of `Fruit/Apple`, which inserts `Pomme]]`

#### Scenario: A name that starts with the typed text

- **WHEN** the typed text after `[[` is `log` and the garden has the pages `Blog`, `Log` and `Logbook`
- **THEN** the candidates are `Log`, `Logbook` and `Blog`, in that order

#### Scenario: A namespace level

- **WHEN** the typed text after `[[` is `Fruit/`
- **THEN** the leading candidates are `Fruit/Apple` and `Fruit/Pear`

#### Scenario: A journal by another date format

- **WHEN** the typed text after `[[` is `2026-01-04` and the journal title format is `MMM do, yyyy`
- **THEN** the candidates include `Jan 4th, 2026`

#### Scenario: A tag with a space

- **WHEN** the typed text after `#` is `mul` and the garden has a page `multi word`
- **THEN** the candidate `multi word` inserts `[[multi word]]`

#### Scenario: A journal by the word for its day

- **WHEN** today is 2026-01-03, the typed text after `[[` is `tom` and the journal title format is `MMM do, yyyy`
- **THEN** the first candidate is `Jan 4th, 2026`, for tomorrow, and it inserts `Jan 4th, 2026]]`

#### Scenario: A page named like the word

- **WHEN** today is 2026-01-03, the typed text after `[[` is `today` and the garden has a page `Today`
- **THEN** the candidates start with `Jan 3rd, 2026` and then `Today`

#### Scenario: Two characters of a word

- **WHEN** today is 2026-01-03 and the typed text after `[[` is `to`
- **THEN** no candidate is for a day

#### Scenario: No date for today

- **WHEN** the caller gives no date and the typed text after `[[` is `today`
- **THEN** no candidate is for a day

## ADDED Requirements

### Requirement: Where a date's journal is

The index SHALL give the title of a date's journal in the garden's `:journal/page-title-format`, and the place the journal is: the start of the file that answers to that title, or of the file Logseq would create, `journals/<date in :journal/file-name-format>.md`, with whether the index holds a document there.

#### Scenario: A journal with a file

- **WHEN** the garden holds `journals/2026_01_02.md` and the date is 2026-01-02
- **THEN** the place is the start of `journals/2026_01_02.md`, and the document exists

#### Scenario: A journal without a file

- **WHEN** the garden holds no journal for 2026-01-03
- **THEN** the place is the start of `journals/2026_01_03.md`, and the document does not exist
