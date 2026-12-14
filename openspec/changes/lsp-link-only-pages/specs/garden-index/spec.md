## ADDED Requirements

### Requirement: Offer pages that only references create

For a page link, a tag or a page-valued property value, the index SHALL also offer each name a link, tag or page-valued property value writes, and each namespace parent of such a name, when no file answers to it, in the spelling of the first document by path that writes it, or as the journal title for a date. It SHALL leave out a name only the occurrence being typed writes, and SHALL rank these names with the others.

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
