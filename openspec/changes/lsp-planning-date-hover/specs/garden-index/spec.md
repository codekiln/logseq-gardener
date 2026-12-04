## ADDED Requirements

### Requirement: The summary at a planning date

At an offset inside no occurrence and in a planning date, as the requirement "The journal of a planning date" reads one, `GardenIndex::summary_at` SHALL return the planning date's range from `<` through `>` with the summary `page_summary` gives for the journal title of the planning date's day.

#### Scenario: A journal with a file and one without

- **WHEN** `journals/2026_12_04.md` holds `- A Friday.`, `pages/Notes.md` holds `[[Dec 4th, 2026]]`, and `pages/Tasks.md` holds `  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>` and `  DEADLINE: <2026-12-05 Sat>`, and a caller asks for the summary at `<`, inside or just after `>` of the first date, and inside the second
- **THEN** the first answer covers `<2026-12-04 Fri 10:00 .+1d>` and its Markdown is `**Dec 4th, 2026**`, `2 references` and `- A Friday.` below a horizontal rule, and the second covers `<2026-12-05 Sat>` and names `journals/2026_12_05.md` as the file go to definition opens

#### Scenario: Not a planning date

- **WHEN** the caller asks at `SCHEDULED`, or inside `<2026-12-04 Fri>` in the block text `- Not planned <2026-12-04 Fri>`
- **THEN** there is no summary
