## MODIFIED Requirements

### Requirement: Title reference-only pages as Logseq does

A reference-only page SHALL take the spelling of the published file that refers to it and spells it on the Logseq app's first load, as the `garden-index` requirement "Spell a page without a file as the Logseq app's first load does" defines: the earliest batch, and within it the file read last, after dropping one slash at each end of the name. The batches SHALL count every file of the garden that Logseq reads, published or not, though only published files give a spelling. A property key whose page the garden's settings allow SHALL count as a reference to its page in lower case; when that file writes the name in several spellings, the spelling SHALL follow the requirement "Spell a page without a file as the last block that names it does" in `garden-graph`, property keys included. A name that spells a date SHALL take the journal title format's title for that date and count as a journal. A name of a page Logseq creates in every graph SHALL take Logseq's spelling. A space before a slash SHALL stay in the parent's title.

#### Scenario: Two spellings

- **WHEN** published blocks write `Typescript` 28 times and `TypeScript` 15 times, and the file that spells the page on the app's first load writes `Typescript`
- **THEN** the reference-only page is titled `Typescript`, and links in either spelling name it

#### Scenario: Within one batch the file read last spells the page

- **WHEN** `journals/2024_01_02.md` writes `[[MacOS]]`, `journals/2024_01_01.md` writes `[[macOS]]`, and they fall in one batch
- **THEN** the reference-only page is titled `macOS`, since Logseq reads the older journal last

#### Scenario: Boundary slash on a tag

- **WHEN** a published block writes `(C#/D♭)` and `D♭)` has no file
- **THEN** the reference-only page is titled `D♭)`, and no page is titled `/D♭)`

#### Scenario: Date without a journal file

- **WHEN** the journal title format is `MMM do, yyyy`, a published block links `[[Nov 18th, 2024]]`, and no journal file has that date
- **THEN** the reference-only page is titled `Nov 18th, 2024` and is a journal

#### Scenario: Space before a slash

- **WHEN** `Mac/OS/App` links `[[MacOS /Applications Folder]]` and neither it nor `MacOS ` has a file
- **THEN** `MacOS /Applications Folder` and `MacOS ` are reference-only pages, and `MacOS ` keeps its trailing space

#### Scenario: A tag and a later property key in one file

- **WHEN** the only published file has a block that tags `#Author` and a later block with the property `Author:: 1`
- **THEN** the reference-only page is titled `author`

#### Scenario: A property key and a later tag in one file

- **WHEN** the only published file has a block with the property `author:: 1` and a later block that tags `#Author`
- **THEN** the reference-only page is titled `Author`
