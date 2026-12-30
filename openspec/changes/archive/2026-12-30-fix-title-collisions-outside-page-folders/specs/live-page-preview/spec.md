## MODIFIED Requirements

### Requirement: Leave out pages that share a title, and serve the rest

When two files in `pages/` or `journals/` have the same page title, such as two pages that both set `title:: Shared`, the preview SHALL leave out every page with that title and the pages under it, print the title on stderr, and serve every other page of the garden. Files outside `pages/` and `journals/` that share a title SHALL follow the markdown-garden-loading rule: the preview SHALL serve the page Logseq keeps.

#### Scenario: Two pages titled Shared

- **WHEN** a garden holds `pages/One.md` and `pages/Two.md`, each with `title:: Shared`
- **THEN** `lsg preview` serves the garden's other pages and stderr names `Shared`
