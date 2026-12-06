## ADDED Requirements

### Requirement: List a page's unlinked references

`lsg lsp` SHALL list `lsg.unlinkedReferences` in `executeCommandProvider`. Given the URI of a page, the command SHALL answer with a list of locations: for each block of another document that writes the page's title or one of its aliases without regard to letter case, the range of the first such name, in path and then source order. A URI outside the garden or of a page with no file SHALL get an empty list.

#### Scenario: A plain mention and a link

- **GIVEN** `pages/Kitchen.md` writes `- A pear tart needs fruit/pear and [[Recipes]].`
- **WHEN** a client runs `lsg.unlinkedReferences` with the URI of `pages/Fruit___Pear.md`
- **THEN** the answer holds one location, in `pages/Kitchen.md`, over `fruit/pear`

#### Scenario: An alias

- **GIVEN** `pages/Fruit___Apple.md` writes `alias:: Malus` and `pages/Kitchen.md` writes `- Malus and FRUIT/APPLE`
- **WHEN** a client runs `lsg.unlinkedReferences` with the URI of `pages/Fruit___Apple.md`
- **THEN** the answer holds one location for that block, over `Malus`

#### Scenario: Only links

- **WHEN** a client runs `lsg.unlinkedReferences` with the URI of `pages/Recipes.md`, which other pages name only as `[[Recipes]]` and `#recipes`
- **THEN** the answer is an empty list

### Requirement: Count an unlinked mention as a whole name outside logbooks

`lsg.unlinkedReferences` SHALL count a name only when no letter, digit, `#` or `[[` comes before it and no letter or digit after it, as the published site's unlinked references do. Text inside a `:LOGBOOK:` drawer SHALL NOT count.

#### Scenario: Tags, links, longer words and logbooks

- **GIVEN** a page writes `#pyrus`, `xpyrus`, `[[Fruit/Pear]]`, `fruit/pears` and a `CLOCK:` line naming `tmux` inside `:LOGBOOK:`
- **WHEN** a client runs `lsg.unlinkedReferences` for the page `Fruit/Pear` with the alias `Pyrus`, or for the page `tmux`
- **THEN** none of those blocks is in the answer

### Requirement: Neovim lists unlinked references in the quickfix list

The documentation page SHALL give a `:LsgUnlinked` command that runs `lsg.unlinkedReferences` with the current buffer's URI and puts the answer in the quickfix list. `mise run lsp:nvim-check` SHALL fail unless `:LsgUnlinked` lists a block that writes the page's title as plain text in an unsaved buffer and leaves out a block that links the page.

#### Scenario: An unsaved buffer

- **GIVEN** an unsaved buffer of `pages/Kitchen.md` writes `- Bake fruit/pear tarts` and `- [[Fruit/Pear]] is a link`
- **WHEN** the check runs `:LsgUnlinked` in `pages/Fruit___Pear.md`
- **THEN** the quickfix list holds one item, line 1 column 8 of `pages/Kitchen.md`
