## ADDED Requirements

### Requirement: Namespace macro spells a title's namespace parent as Logseq keeps it

Hover on a `{{namespace …}}` macro SHALL list each namespace parent of a page title that has no file in the spelling the `garden-index` requirement "Spell a title's namespace parent as Logseq keeps it" gives it, and label it with the last segment of that spelling. The namespace picker SHALL name such a parent the same way.

#### Scenario: A journal link respells a parent in the hover

- **WHEN** `pages/Claude___Code___How To___Install.md` exists, `journals/2026_01_02.md` writes `[[Claude/Code/How to/Install]]`, and a client hovers `{{namespace Claude/Code}}`
- **THEN** the list holds `- How to`, with `Install` under it
