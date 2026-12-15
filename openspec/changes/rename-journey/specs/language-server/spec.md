## ADDED Requirements

### Requirement: Run the rename journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` pages with a file that the garden's latest journals link and that the garden links at most fifty times, leaving out a page on the same namespace path as one already taken. For each page it SHALL, on its copy of the garden, write a link to the page in today's journal, check that go to definition opens a file, rename the page at the link with `vim.lsp.buf.rename` to its name and ` Renamed`, run `:wall`, and check that the old file is gone, that the journal's link holds the new name and leads to another file, that no page or journal writes `[[` and the old name followed by `]]` or `/`, in any letter case, and that the pages and journals write the new name in that way at least as often as they wrote the old one before the rename.

#### Scenario: The fixture garden
- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`
- **THEN** the rename journey renames the sampled pages, every step passes, and the task exits 0

#### Scenario: A page under a sampled page
- **WHEN** the latest journals link both `Fruit` and `Fruit/Apple`, and the sample takes `Fruit`
- **THEN** the sample leaves out `Fruit/Apple`, which moves with the rename of `Fruit`
