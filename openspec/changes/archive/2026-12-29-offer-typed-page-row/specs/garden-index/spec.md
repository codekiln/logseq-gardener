## MODIFIED Requirements

### Requirement: Page name candidates

For a page link or a tag, the index SHALL search every page name Logseq 0.10.15's `[[` menu searches: the title of every page and journal, every alias as its page writes it, every namespace parent of a title, including a parent that has no file, every name that only links, tags and property values write, the pages Logseq makes for property keys and the pages it creates in every graph. A journal's title is its date in the garden's `:journal/page-title-format`. Blank typed text SHALL offer no names, as Logseq's menu shows none. The index SHALL leave out the page being edited, as Logseq's `get-matched-pages` does.

The index SHALL find names with the shared page search, the port of Logseq's `page-search`, and SHALL order them as Logseq's [`[[` menu](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L148) does. When a found name equals the typed text, compared without regard to letter case and with one leading and one trailing `/` removed, it SHALL order all found names by length and then by name. Otherwise it SHALL put the names that start with the typed text, without regard to letter case, before the others, and order each group by length and then by name. An alias candidate SHALL name the page it belongs to and SHALL insert the alias.

When no found name equals the typed text, Logseq's menu also lists the typed text as a row: first, or second when the first found name starts with the typed text. The row shows the page that has that name, and reads "New page" only when no page has it ([`item-render`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L150-L167)). When the typed text, without the spaces at its ends and without regard to letter case, is a name the index searches, the index SHALL offer that page in the row's place, unless it is the page being edited or the journal offered for the typed date. Otherwise it SHALL leave out the row. This offers a page that the search misses, such as `19/9/4`, whose search text is `1994`, and `)`, whose search text is empty, since the search drops spaces, brackets, slashes, underscores and parentheses. Every kind of page the index searches gets the row the same way, since the row looks the name up among those names: a page with a file, a name that only links, tags or property values write, an alias, a namespace parent without a file, a journal, a name in another letter case, a page marked `public:: false`, and the pages Logseq makes for property keys and in every graph. A file under `:hidden` gives no name, so it gets no row.

When the typed text spells a date in a format Logseq accepts, the index SHALL also offer that date's journal title, whether or not the journal has a file. When the caller gives today's date and the typed text holds at least three characters that start `today`, `tomorrow` or `yesterday`, without regard to letter case, the index SHALL offer the journal title of that day ahead of every other name, whether or not the journal has a file, and SHALL say which day the candidate is for.

A candidate's inserted text SHALL be the name followed by `]]` for a page link. For a tag it SHALL be the name when Logseq reads `#name` as that one tag, and `[[name]]` otherwise.

The index SHALL search a page marked `public:: false`, because Logseq's menu offers it even though the published site leaves it out. The index SHALL NOT read a file in a folder listed under `:hidden` in `logseq/config.edn`, so a name from that file is searched only when another page writes it.

#### Scenario: Every kind of page

- **WHEN** the typed text after `[[` is `fru`, `pom`, `tool`, `swe`, `cat`, `jan`, `col`, `wait` and `conte` in the fixture garden
- **THEN** the candidates include the page with a file `Fruit/Apple`, written in another letter case, the alias `Pomme`, the namespace parent without a file `Tools`, the name `sweet` that only a `tags::` value writes, the name `Category` that only a link in a property value writes, the journal with a file `Jan 2nd, 2026`, the property key page `colour`, and the pages Logseq creates in every graph `WAIT` and `Contents`. A journal without a file and a name that only a block's link writes have scenarios of their own: "A journal by another date format" and "A name that only a link writes".

#### Scenario: A title and an alias

- **WHEN** the typed text after `[[` is `pom` in the fixture garden
- **THEN** the candidates include `Pomme`, an alias of `Fruit/Apple`, which inserts `Pomme]]`

#### Scenario: An exact name puts the shortest names first

- **WHEN** the typed text after `[[` is `log` and the garden has the pages `Blog`, `Log` and `Logbook`
- **THEN** the candidates are `Log`, `Blog` and `Logbook`, in that order

#### Scenario: Names that start with the typed text

- **WHEN** the typed text after `[[` is `lo` and the garden has the pages `Blog`, `Log` and `Logbook`
- **THEN** the candidates are `Log`, `Logbook` and `Blog`, in that order

#### Scenario: A page the search leaves out

- **WHEN** a block writes `[[)]]` and the typed text after `[[` is `)`
- **THEN** the only candidate is `)`

#### Scenario: Typed text that names no page

- **WHEN** the typed text after `[[` is `19/9/5` and no page has that name
- **THEN** no candidate is `19/9/5`

#### Scenario: An alias in another letter case

- **WHEN** the typed text after `[[` is `mise file task` and the garden has a page `mise/Task/File` with the alias `mise File Tasks` and a link to `mise file task runner`
- **THEN** the first candidate is `mise File Tasks`

#### Scenario: A namespace and a slash

- **WHEN** the typed text after `[[` is `Fruit/` in the fixture garden
- **THEN** the candidates start with `Fruit`, `Fruit/Pear` and `Fruit/Apple`

#### Scenario: Nothing typed

- **WHEN** the typed text after `[[` is empty
- **THEN** there are no candidates

#### Scenario: A name that only a link writes

- **WHEN** a page writes `[[Brand Old Thing]]` and the typed text after `[[` is `Brand` in another block of the same buffer
- **THEN** the candidates include `Brand Old Thing`

#### Scenario: The page being edited

- **WHEN** the typed text after `[[` is `Recipes` in the page `Recipes`
- **THEN** no candidate is `Recipes`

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
