## ADDED Requirements

### Requirement: Go to definition on a planning date

When no link, tag, embed, block reference or property value is at the position, the server SHALL answer `textDocument/definition` on a planning date, as the index reads one, with one location at line 0, character 0 of the journal of its date: the journal's file, or the file Logseq would create for it. It SHALL create no file. The keyword before the date SHALL lead nowhere.

#### Scenario: A journal with a file and one without

- **WHEN** the garden holds `journals/2026_12_04.md` and a client asks for the definition of `<2026-12-04 Fri 10:00 .+1w>` after `SCHEDULED: `, or of `<2026-12-09 Wed>` after `DEADLINE: `
- **THEN** the answers are the start of `journals/2026_12_04.md` and of `journals/2026_12_09.md`, and `journals/2026_12_09.md` does not exist afterwards

#### Scenario: Not a planning date

- **WHEN** a client asks on `SCHEDULED` itself, or on `<2026-12-04 Fri>` in the block text `- Note SCHEDULED: <2026-12-04 Fri>`
- **THEN** the answer is null
