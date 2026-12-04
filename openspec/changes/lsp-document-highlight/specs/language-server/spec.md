## ADDED Requirements

### Requirement: Document highlights

The server SHALL advertise `documentHighlightProvider` and answer `textDocument/documentHighlight` with the ranges in the requested document that the index lists as highlights at the position, each with the kind `Write` for a declaration and `Read` otherwise. In plain text the answer SHALL be null.

#### Scenario: A page, its alias and a journal

- **WHEN** `pages/Pear.md` writes `alias:: Pyrus`, `pages/Notes.md` writes `alias:: Jottings`, `[[Pear]]`, `#pyrus`, `[[Jottings]]`, `SCHEDULED: <2026-12-04 Fri>` and `[[Dec 4th, 2026]]`, and a client asks at each in `pages/Notes.md`
- **THEN** at `[[Pear]]` the answer marks `[[Pear]]` and `#pyrus` as `Read`; at `[[Jottings]]` it marks the `Jottings` of `alias::` as `Write` and the link as `Read`; and at the date or the journal link it marks both as `Read`

#### Scenario: Plain text

- **WHEN** a client asks in plain text
- **THEN** the answer is null
