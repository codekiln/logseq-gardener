## ADDED Requirements

### Requirement: Find references on a journal

On a journal, or on a link to one, the server SHALL answer `textDocument/references` with the planning dates of the journal's day among the other locations, as the index gives them. The text of an open buffer SHALL count as the text of its file.

#### Scenario: From the text of a journal

- **WHEN** the garden holds `journals/2026_12_04.md` and a page with `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>`, and a client asks for references in the journal's text
- **THEN** the location is the range of `<2026-12-04 Fri 10:00 .+1w>`, after the start of the journal's file when the request sets `includeDeclaration`

#### Scenario: From a link to a journal without a file

- **WHEN** a page holds `  DEADLINE: <2026-12-09 Wed>` and `[[Dec 9th, 2026]]`, and a client asks for the references of the link
- **THEN** the locations are both ranges in source order

#### Scenario: An unsaved edit

- **WHEN** an open buffer changes `<2026-12-09 Wed>` to `<2026-12-04 Fri>` and a client asks for references in `journals/2026_12_04.md`
- **THEN** the list holds two locations
