## ADDED Requirements

### Requirement: Run the tag journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` names that any file of the garden writes after `#` or in a `tags::` value, leaving out journals. For each name it SHALL, in today's journal, type `- Note #` and the start of the name, four characters at a time and never past its first space, until completion lists the page among its first ten items; check that accepting the item writes `#` and the name, or `#[[`, the name and `]]`, the bracketed form being the only one allowed for a name with a space; and check that go to definition leads inside the garden, to a file under `pages/` when the page has a file.

#### Scenario: A tag whose page has no file
- **WHEN** the garden writes `#Technical` and no file holds that page
- **THEN** go to definition leads to the file Logseq would create for it, which does not exist, and the step passes

### Requirement: Give each journey its own copy of the garden

`mise run lsp:journeys` SHALL run each journey on a fresh copy of the garden, so that the edits one journey makes, such as a rename, do not change the names another journey samples.

#### Scenario: A rename before the tag journey
- **WHEN** the rename journey renames `Recipes` and the tag journey then samples `recipes`
- **THEN** the tag journey finds `Recipes` in its copy and its steps pass
