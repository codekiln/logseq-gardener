## MODIFIED Requirements

### Requirement: Documented Neovim setup

The docs graph SHALL hold the page `lsg/How To/Edit a Garden in Neovim`, which SHALL begin with the lazy.nvim spec that installs the Neovim plugin, then give the plugin's default keys and options, a setup for Neovim without lazy.nvim, and LazyVim's keys that follow a link, list references and show a hover. `lsg/Ref/Command Line` SHALL link to the page. In this spec, the documented configuration is the plugin with its default options. `mise run lsp:nvim-check` SHALL run `nvim --headless --clean` with the checkout added to `runtimepath` and `require("lsg").setup()` against a copy of the fixture garden, and fail unless the client attaches to a page buffer, answers `lsg/status`, and `vim.lsp.buf.definition()` opens the file a fixture link leads to, for a page with a file and for a page without one. `mise run ci` SHALL run the task, with Neovim pinned in `mise.toml`.

#### Scenario: Run the documented configuration

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** headless Neovim attaches a client named `logseq_gardener` to a fixture page and the task exits with status 0

#### Scenario: The plugin changes

- **WHEN** a change to the plugin stops the client from attaching
- **THEN** `mise run ci` fails at the Neovim check

#### Scenario: Follow a link in Neovim

- **WHEN** the task calls `vim.lsp.buf.definition()` with the cursor on `[[Malus]]` and then on `[[Fruit/Quince]]` in `pages/Recipes.md`
- **THEN** Neovim's current buffer becomes `pages/Fruit___Apple.md` and then `pages/Fruit___Quince.md`, and the copy of the garden holds no `pages/Fruit___Quince.md`

### Requirement: Fold the outline in Neovim

The page `lsg/How To/Edit a Garden in Neovim` SHALL say that the plugin folds a page's outline by block and closes the blocks Logseq shows collapsed when a page opens, and how to turn that off. `mise run lsp:nvim-check` SHALL fail unless, with the plugin's defaults, closing the fold at a block's bullet hides that block's children and leaves the next top-level block visible.

#### Scenario: Fold a block in Neovim

- **WHEN** the task opens `pages/Recipes.md` with the plugin's defaults and closes the fold on the line `- Apple cake #[[multi word]] #sweet`
- **THEN** the lines of that block's children are inside the closed fold and the line `- Pear tart` is not

### Requirement: Neovim opens a day's journal

The page `lsg/How To/Edit a Garden in Neovim` SHALL give `:Lsg journal` and its keys. `mise run lsp:nvim-check` SHALL run `:Lsg journal` with the plugin and fail unless Neovim shows the journal of a date with a file, of a date without one, of today and of tomorrow, and creates no file.

#### Scenario: The check opens journals

- **WHEN** the task runs `:Lsg journal 2026-01-04` in the fixture garden
- **THEN** the current buffer is `journals/2026_01_04.md`, and the garden holds no such file

### Requirement: Neovim shows a block reference's text

The page `lsg/How To/Edit a Garden in Neovim` SHALL say that the plugin shows a referenced block's text after the reference, and how to turn that off. `mise run lsp:nvim-check` SHALL fail unless, with the plugin's defaults, Neovim holds the hint of the referenced block's first line for the block embed in `pages/Recipes.md`.

#### Scenario: A hint in Neovim

- **WHEN** the task opens `pages/Recipes.md` with the plugin's defaults
- **THEN** `vim.lsp.inlay_hint.get()` holds one hint, on the line of `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with the label `Store apart from [[Fruit/Pear]].`

### Requirement: Neovim copies a block reference

The page `lsg/How To/Edit a Garden in Neovim` SHALL give `:Lsg ref` and `:Lsg embed` and their keys, which run `lsg.blockReference` at the cursor and put the reference, or the embed, in the unnamed register and the system clipboard. `mise run lsp:nvim-check` SHALL run them with the plugin and fail unless `:Lsg ref` copies a reference, the buffer gains the id line, a second run copies the same reference and `:Lsg embed` copies the embed.

#### Scenario: A block without an id in Neovim

- **WHEN** the task runs `:Lsg ref` on `- Pear tart` in `pages/Recipes.md`
- **THEN** the unnamed register holds `((<id>))` and the buffer holds `  id:: <id>` after `  type:: recipe`

### Requirement: Neovim moves a block to its next task state

The page `lsg/How To/Edit a Garden in Neovim` SHALL give `:Lsg task` and its key, which run `lsg.cycleTask` at the cursor, and SHALL say which markers the cycle writes, which clock lines it writes, and when the server changes nothing. `mise run lsp:nvim-check` SHALL run `:Lsg task` with the plugin on `- Ideas` in the fixture garden, which tracks time, and fail unless the line reads `- LATER Ideas`, a second run writes `- NOW Ideas` with a logbook that holds an open clock line, and a third run writes `- DONE Ideas` and closes that line.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports that `:Lsg task` wrote `- LATER Ideas`, then `NOW` with an open clock line, then `DONE` with the closed line, and the task exits with status 0

### Requirement: Neovim moves the blocks of a range

`:Lsg task` SHALL take a line range and run `lsg.cycleTask` with a range from the start of its first line to the start of the line after its last, and the plugin's task key SHALL do the same in visual mode. `mise run lsp:nvim-check` SHALL run `:Lsg task` on a range of three lines of the fixture garden, which tracks time, and fail unless each line reads as the scenario says.

#### Scenario: The three lines

- **WHEN** the check runs `:Lsg task` on the lines of `- Ideas`, a `DONE` block and a `LATER` block
- **THEN** the first line reads `- LATER Ideas`, the `DONE` block has no marker and the `LATER` block stays as it is

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports that `:Lsg task` with a range wrote `LATER` on `- Ideas` and took `DONE` from the block under it, and the task exits with status 0

### Requirement: Neovim sets a block's priority

The page `lsg/How To/Edit a Garden in Neovim` SHALL give `:Lsg priority` and its keys, which take the letter and an optional line range and run `lsg.setPriority`. `mise run lsp:nvim-check` SHALL run `:Lsg priority` with the plugin and fail unless `- Ideas` reads `- [#B] Ideas` after `:Lsg priority B`, and a range of three lines gets `[#A]` on each block after `:Lsg priority A`.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports what `:Lsg priority` wrote, and the task exits with status 0

### Requirement: Neovim steps to the next and previous journal

The plugin SHALL map `]j` and `[j` in a garden buffer to `:Lsg journal next` and `:Lsg journal previous`. `mise run lsp:nvim-check` SHALL fail unless those keys open the journal of the day after and before the one in the current buffer, including a journal without a file.

#### Scenario: Stepping from a journal without a file

- **GIVEN** the current buffer is `journals/2026_01_04.md`, which has no file
- **WHEN** the check presses `]j`, then `[j`
- **THEN** the current buffer is `journals/2026_01_05.md`, then `journals/2026_01_04.md`

### Requirement: Neovim lists unlinked references in the quickfix list

The page `lsg/How To/Edit a Garden in Neovim` SHALL give `:Lsg unlinked` and its key, which run `lsg.unlinkedReferences` with the current buffer's URI and put the answer in the quickfix list. `mise run lsp:nvim-check` SHALL fail unless `:Lsg unlinked` lists a block that writes the page's title as plain text in an unsaved buffer and leaves out a block that links the page.

#### Scenario: An unsaved buffer

- **GIVEN** an unsaved buffer of `pages/Kitchen.md` writes `- Bake fruit/pear tarts` and `- [[Fruit/Pear]] is a link`
- **WHEN** the check runs `:Lsg unlinked` in `pages/Fruit___Pear.md`
- **THEN** the quickfix list holds one item, line 1 column 8 of `pages/Kitchen.md`

### Requirement: Run journeys in headless Neovim

`mise run lsp:journeys <garden>` SHALL build the release binary and run headless Neovim with the plugin loaded from the checkout on a copy of the garden. For each name it samples from the garden's latest journals, it SHALL open today's journal with `:Lsg journal`, type `[[` and the start of the name, keep typing until the page is in the first ten completion items, accept the item, and go to its definition. It SHALL report each step as passed or failed, and with `--check` SHALL exit 1 when a checked step fails.

#### Scenario: Link a page and follow the link

- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`
- **THEN** each sampled name's line reads `- [[name]]` after the item is accepted, go to definition opens a file inside the garden, and the task exits 0

#### Scenario: The garden is left unchanged

- **WHEN** the task finishes on a garden
- **THEN** the garden's git status is the same as before the run

### Requirement: Run the task journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` texts of the tasks the garden's latest journals write, without their markers and leaving out texts with a slash, or one stand-in text when they write none. For each text it SHALL, in today's journal and with the plugin's `:Lsg task` command, write the text and `/todo`, check that completion offers `TODO` and that applying it writes `TODO` at the start of the block, run `:Lsg task` and check for `DOING`, run it again and check for `DONE`, and run it on a block without a marker and check for the first marker of the garden's workflow: `TODO` when `logseq/config.edn` sets `:preferred-workflow :todo`, otherwise `LATER`. When the garden tracks time, the block SHALL hold an open clock line after `DOING` and a closed one after `DONE`; when it sets `:feature/enable-timetracking? false`, the block SHALL hold no clock line. The report SHALL name the workflow and whether the garden tracks time.

#### Scenario: The fixture garden

- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`, whose journals write no task and which tracks time
- **THEN** the task journey uses the stand-in text, finds an open clock line after `DOING` and a closed one after `DONE`, every step passes, and the task exits 0

#### Scenario: A garden with the TODO workflow and no time tracking

- **WHEN** the garden sets `:preferred-workflow :todo` and `:feature/enable-timetracking? false`
- **THEN** the journey expects no clock line after `DOING` or `DONE`, and `TODO` on a block without a marker

### Requirement: Pick a page under a namespace in Neovim

The plugin's `:Lsg hierarchy` and its key, and the code lens command `lsg.namespacePages`, SHALL offer the pages under the page in the buffer with `vim.ui.select` and open the one picked, and `mise run lsp:nvim-check` SHALL check them on the fixture garden.

#### Scenario: Pick Fruit/Pear

- **WHEN** `:Lsg hierarchy` runs in `pages/Fruit.md` of the fixture garden and `Fruit/Pear` is picked
- **THEN** it offered `Fruit/Apple`, `Fruit/Pear` and `Fruit/Quince (no file)`, and `pages/Fruit___Pear.md` is open
