## ADDED Requirements

### Requirement: Find references on a planning date

When no link, tag, embed, block reference or property value is at the position, the server SHALL answer `textDocument/references` on a planning date, as the index reads one, as it answers on a link to the journal of its day: the links to that journal and every planning date of the day, the one at the position included. The keyword before the date SHALL count as ordinary text.

#### Scenario: A day with a journal and one without

- **WHEN** the garden holds `journals/2026_12_04.md`, a page with `[[Dec 4th, 2026]]`, and `pages/Garden.md` with `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>`, `  DEADLINE: <2026-12-09 Wed>` and `[[Dec 9th, 2026]]`, and a client asks for references on each date
- **THEN** the first answer is the start of the journal's file when the request sets `includeDeclaration`, `<2026-12-04 Fri 10:00 .+1w>` and `[[Dec 4th, 2026]]`, and the second is `<2026-12-09 Wed>` and `[[Dec 9th, 2026]]`

#### Scenario: The keyword

- **WHEN** a client asks for references on `DEADLINE` in `pages/Garden.md`, which nothing links to
- **THEN** the answer is empty
