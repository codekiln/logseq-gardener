## ADDED Requirements

### Requirement: Hover on a planning date

When no link, tag, embed, block reference or property value is at the position, the server SHALL answer `textDocument/hover` on a planning date, as the index reads one, with the Markdown it shows on a link to the journal of its day, and the range of the date from `<` through `>`. The keyword before the date SHALL count as ordinary text.

#### Scenario: A day with a journal and one without

- **WHEN** the garden holds `journals/2026_12_04.md` with `- A Friday.`, a page with `[[Dec 4th, 2026]]`, and `pages/Garden.md` with `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>` and `  DEADLINE: <2026-12-09 Wed>`, and a client hovers each date
- **THEN** the first value is `**Dec 4th, 2026**`, `2 references` and `- A Friday.` below a horizontal rule, with a range over `<2026-12-04 Fri 10:00 .+1w>`, and the second value names `journals/2026_12_09.md` as the file go to definition opens

#### Scenario: The keyword

- **WHEN** a client hovers `DEADLINE` in `pages/Garden.md`
- **THEN** the answer is null
