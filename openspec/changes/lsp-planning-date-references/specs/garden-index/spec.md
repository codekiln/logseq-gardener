## ADDED Requirements

### Requirement: The subject at a planning date

At an offset inside no occurrence and in a planning date, as the requirement "The journal of a planning date" reads one, `GardenIndex::subject_at` SHALL return the page that `page_id` gives for the journal title of the planning date's day, in place of the document's own page.

#### Scenario: A journal with a file and one without

- **WHEN** `journals/2026_12_04.md` exists and `pages/Tasks.md` holds `  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>` and `  DEADLINE: <2026-12-05 Sat>`, and a caller asks for the subject at `<`, inside or just after `>` of the first date, and inside the second
- **THEN** the subject is the document `journals/2026_12_04.md` for the first, and `page_id("Dec 5th, 2026")` for the second

#### Scenario: Not a planning date

- **WHEN** the caller asks at `SCHEDULED`, or inside `<2026-12-04 Fri>` in the block text `- Not planned <2026-12-04 Fri>`
- **THEN** the subject is the document `pages/Tasks.md`
