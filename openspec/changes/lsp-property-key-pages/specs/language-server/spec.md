## MODIFIED Requirements

### Requirement: Go to definition

The server SHALL answer `textDocument/definition` from `GardenIndex::definition_at`. On a page link, tag, page embed or page name in a property value it SHALL return the location of the page's file at line 0, character 0, following aliases, namespace names and journal dates in any format Logseq accepts. On a block reference, block embed or `id::` value it SHALL return the location of the block's first line. For a page or journal without a file it SHALL return a location in the file Logseq would create, at line 0, character 0, and SHALL create no file. For a name several pages answer to it SHALL return one location per page. On a property key it SHALL return the location of the key's page, named as Logseq names it, unless `:property-pages/enabled?` is neither `true` nor `nil`. It SHALL return null in ordinary text and an empty list for a block id that no block writes and for a property key when property pages are off.

#### Scenario: Each kind of page link

- **WHEN** a client asks for the definition of `[[Fruit/Apple]]`, `[[fruit/apple]]`, the alias `[[Malus]]`, `#recipes`, `#[[multi word]]`, `[the pear page]([[Fruit/Pear]])`, `{{embed [[Fruit/Pear]]}}`, the bare name `Malus` in `alias::` and `[[Fruit]]` in `tags::` of the fixture garden
- **THEN** each answer is one location at the start of the file of the page the name leads to

#### Scenario: A journal date in another format

- **WHEN** the garden titles journals `MMM do, yyyy` and a client asks for the definition of `[[2026-01-03]]`
- **THEN** the answer is the start of `journals/2026_01_03.md`

#### Scenario: A page without a file

- **WHEN** a client asks for the definition of `[[Fruit/Quince]]`, which has no file, in a garden that uses `:triple-lowbar`
- **THEN** the answer is line 0, character 0 of `pages/Fruit___Quince.md`, and that file does not exist afterwards

#### Scenario: The legacy format and a journal file format of the garden's own

- **WHEN** `logseq/config.edn` holds only `:journal/file-name-format "yyyy-MM-dd"` and a client asks for the definitions of `[[Fruit/Quince]]`, `[[What is 50%?]]` and `[[Jan 4th, 2026]]`
- **THEN** the answers name `pages/Fruit%2FQuince.md`, `pages/What is 50%25%3F.md` and `journals/2026-01-04.md`

#### Scenario: A block reference and a block embed

- **WHEN** a client asks for the definition of `((66f1a2b0-0000-4000-8000-000000000004))` or of `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with `utf-8` or `utf-16` positions
- **THEN** the answer is the range of the first line of the block that writes the id, from its dash to the end of the line

#### Scenario: A property key

- **WHEN** a client asks for the definition of `serves` in `serves:: 8` of the fixture garden, and of `Due_Date` in a page that writes `Due_Date:: soon`
- **THEN** the answers are line 0, character 0 of `pages/serves.md` and of `pages/due-date.md`, and neither file exists afterwards

#### Scenario: A property key with property pages off

- **WHEN** `logseq/config.edn` holds `:property-pages/enabled? false` and a client asks for the definition of `serves`
- **THEN** the answer is an empty list

#### Scenario: Ordinary text

- **WHEN** a client asks for the definition at a position inside ordinary words
- **THEN** the answer is null

### Requirement: Hover

The server SHALL answer `textDocument/hover` from `GardenIndex::summary_at` with Markdown content and the range of the occurrence under the pointer. On a property key it SHALL show the summary of the key's page, with the key's range, unless `:property-pages/enabled?` is neither `true` nor `nil`. It SHALL answer null in ordinary text and on a property key when property pages are off.

#### Scenario: A block embed

- **WHEN** a client hovers `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}` in the fixture garden
- **THEN** the content kind is `markdown`, the value starts with `**Fruit/Apple** › Keeps for months in a cool cellar.`, continues with the block's text `Store apart from [[Fruit/Pear]].` and ends with `1 reference`, and the range covers the whole embed

#### Scenario: A page link

- **WHEN** a client hovers `[[Malus]]`
- **THEN** the value shows `**Fruit/Apple**`, `Aliases: Malus, Pomme`, `4 references` and the page's first lines

#### Scenario: A page without a file

- **WHEN** a client hovers `[[Fruit/Quince]]`
- **THEN** the value names `pages/Fruit___Quince.md` as the file go to definition opens

#### Scenario: A block that is gone

- **WHEN** a client hovers a block reference whose id no block writes
- **THEN** the value is `No block has this id.`

#### Scenario: A property key

- **WHEN** a client hovers `serves` in `serves:: 8`
- **THEN** the value starts with `**serves**`, names `pages/serves.md` as the file go to definition opens, and the range covers `serves`

#### Scenario: A property key with property pages off

- **WHEN** `logseq/config.edn` holds `:property-pages/enabled? false` and a client hovers `serves`
- **THEN** the answer is null
