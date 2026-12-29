## MODIFIED Requirements

### Requirement: Offer pages that only references create

For a page link, a tag or a page-valued property value, the index SHALL also offer each name a link, tag or page-valued property value writes, and each namespace parent of such a name, when no file answers to it, in the spelling Logseq 0.10.15 keeps, or as the journal title for a date. It SHALL leave out a name only the occurrence being typed writes, and SHALL rank these names with the others.

The spelling Logseq keeps SHALL be that of the first document, in Logseq's read order, that refers to the page: the journals first, newest first, then the other files by path. A document refers to the page when it writes the name, a longer name under it, or a property key whose page it is. A property key names its page in lower case, as Logseq's `extract-properties` lower-cases it ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L204-L238)). Within that document, the spelling SHALL follow the requirement "Spell a page without a file as the last block that names it does" in `garden-graph`. A page Logseq creates in every graph, such as `NOW`, SHALL keep Logseq's spelling.

A page with a file, and an alias, take their own titles and are outside this requirement. A file hidden by `:hidden` is not read, so it writes no name; `public:: false` changes what is published, not what the editor offers.

#### Scenario: A page only a link names

- **WHEN** `pages/Recipes.md` links `[[Fruit/Quince]]`, no file holds that page, and the typed text after `[[` is `Quin`
- **THEN** the candidates are `Fruit/Quince`, which inserts `Fruit/Quince]]`

#### Scenario: Beneath a typed namespace

- **WHEN** the typed text after `[[` is `Fruit/`
- **THEN** the candidates include `Fruit/Quince`

#### Scenario: A name only tags write

- **WHEN** blocks write only `#sweet` and `tags:: sweet`, and the typed text after `#` is `swe`
- **THEN** the candidates are `sweet`

#### Scenario: The tag being typed

- **WHEN** a buffer holds `- Cake #fru` with the cursor at its end, and nothing else writes `fru`
- **THEN** no candidate is `fru`

#### Scenario: The newest journal spells the page

- **WHEN** `journals/2025_01_01.md` links `[[Gadget]]`, `journals/2026_01_01.md` links `[[gadget]]`, and no file holds the page
- **THEN** the candidate reads `gadget`

#### Scenario: A property key read first

- **WHEN** `pages/A.md` has the property `author:: [[Someone]]`, `pages/B.md` tags `#Author`, and no file holds the page
- **THEN** the candidate reads `author`

#### Scenario: A property value names the page

- **WHEN** `pages/A.md` has `tags:: [[Pulley]]`, `pages/B.md` links `[[pulley]]`, and no file holds the page
- **THEN** the candidate reads `Pulley`

#### Scenario: One file writes two spellings

- **WHEN** a file's first block links `[[Lever]]`, its second block links `[[lever]]`, and no file holds the page
- **THEN** the candidate reads `lever`

#### Scenario: A namespace parent written first

- **WHEN** `journals/2025_01_01.md` links `[[zsh]]`, `journals/2026_01_01.md` links `[[Zsh/Init/File]]`, and no file holds `zsh`
- **THEN** the candidate for `zsh` reads `Zsh`

#### Scenario: A page Logseq creates

- **WHEN** a file links `[[Now/Page]]` and no file holds `NOW`
- **THEN** the namespace parent reads `NOW`
