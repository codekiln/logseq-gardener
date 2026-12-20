## MODIFIED Requirements

### Requirement: Page name candidates

For a page link or a tag, the index SHALL search every page name Logseq 0.10.15's `[[` menu searches: the title of every page and journal, every alias as its page writes it, every namespace parent of a title, including a parent that has no file, every name that only links, tags and property values write, the pages Logseq makes for property keys and the pages it creates in every graph. A journal's title is its date in the garden's `:journal/page-title-format`. Blank typed text SHALL offer no names, as Logseq's menu shows none. The index SHALL leave out the page being edited, as Logseq's `get-matched-pages` does.

The index SHALL find names with the shared page search, the port of Logseq's `page-search`, and SHALL order them as Logseq's [`[[` menu](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L148) does. When a found name equals the typed text, compared without regard to letter case and with one leading and one trailing `/` removed, it SHALL order all found names by length and then by name. Otherwise it SHALL put the names that start with the typed text, without regard to letter case, before the others, and order each group by length and then by name. It SHALL leave out Logseq's "New page" row. An alias candidate SHALL name the page it belongs to and SHALL insert the alias.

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

### Requirement: Property candidates

For a property key, the index SHALL offer the keys written in the garden and SHALL leave out Logseq's card scheduling properties and the keys in `:block-hidden-properties`. It SHALL rank keys in groups: a key equal to the typed text, then a key that starts with the typed text, then the other keys. It SHALL order each group with Logseq's fuzzy page score, comparing without regard to letter case, then by how many lines write the key, and SHALL leave out a key that scores zero. A key candidate SHALL insert the key, `::` and a space.

For a property value, the index SHALL offer the values already written for that key, ranked the same way. For `tags`, `alias` and `aliases`, whose values Logseq reads as page names separated by commas, it SHALL offer page name candidates for the name being typed after the last comma.

#### Scenario: Keys without hidden ones

- **WHEN** a garden writes `type::`, `card-last-score::` and a key listed in `:block-hidden-properties`
- **THEN** the key candidates include `type` and leave out the other two

#### Scenario: Values of a key

- **WHEN** the typed text after `type::` is `rec` and a block writes `type:: recipe`
- **THEN** the candidates include `recipe`

#### Scenario: A page name in `tags::`

- **WHEN** the typed text is `tags:: sweet, Fru`
- **THEN** the candidates are page name candidates for `Fru`, and the replaced range is `Fru`
