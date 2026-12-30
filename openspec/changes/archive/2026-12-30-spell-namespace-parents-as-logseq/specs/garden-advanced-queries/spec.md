## ADDED Requirements

### Requirement: Name a page without a file as Logseq keeps it

An advanced query SHALL read `:block/original-name` of a page no file holds, whether links name it or it is a namespace parent of a title, in the spelling the `garden-index` requirements "Offer pages that only references create" and "Spell a title's namespace parent as Logseq keeps it" give it, not in lower case.

#### Scenario: A namespace parent's original name

- **WHEN** `journals/2026_01_02.md` writes `[[Rulesync/Skill/B]]`, `pages/rulesync___Skill___A.md` exists, and a query runs `[:find ?n :where [?p :block/name "rulesync"] [?p :block/original-name ?n]]`
- **THEN** the query answers `Rulesync`
