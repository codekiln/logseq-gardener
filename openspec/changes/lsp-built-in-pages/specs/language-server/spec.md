## ADDED Requirements

### Requirement: Offer Logseq's built-in pages in completion

Completion after `[[`, `#` and in a `tags::` value SHALL offer each page Logseq 0.10.15 creates in every graph (the task markers, the priorities `A`, `B` and `C`, `Favorites`, `Contents` and `card`) in Logseq's spelling, as an item of kind File with the `detail` `built-in page`. A page file with the same name SHALL take its place.

#### Scenario: A task marker nothing links to
- **WHEN** no file or link names `WAITING` and the user types `[[wait`
- **THEN** completion offers `WAIT` and `WAITING` with the `detail` `built-in page`

#### Scenario: A page file with a built-in name
- **WHEN** the garden has `pages/todo.md` and the user types `[[tod`
- **THEN** completion offers that page as a page with a file, once
