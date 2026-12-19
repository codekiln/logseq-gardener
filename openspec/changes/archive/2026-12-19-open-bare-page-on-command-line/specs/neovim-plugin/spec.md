## MODIFIED Requirements

### Requirement: The Lsg command

`:Lsg` SHALL take the subcommands `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task` and `priority`, and `:Lsg <Tab>` SHALL list them. `:Lsg` SHALL take a line range, which only `task` and `priority` use. Each SHALL run its server command in the current buffer's `logseq_gardener` client:

- `journal [day]` runs `lsg.openJournal` with the day, `today` when none is given, and the current buffer's URI. The day is `today`, `tomorrow`, `yesterday`, `next`, `previous` or a date.
- `page [name]` runs `lsg.openPage` with the name. With no name, it types `:Lsg page ` on the command line, as `<localleader>p` does, and the person types the name there. The command line completes names with the server's `lsg.pageNames` answer for the text typed so far.
- `hierarchy` runs `lsg.namespacePages` with the current buffer's URI, offers the answer with `vim.ui.select`, marking a page without a file `(no file)`, and opens the page picked.
- `status` sends `lsg/status` and shows the Logseq graph root, the number of pages and the server's version.
- `unlinked` runs `lsg.unlinkedReferences` with the current buffer's URI and puts the answer in the quickfix list, or says there are none.
- `ref` and `embed` run `lsg.blockReference` at the cursor and put the reference, or the embed, in the unnamed register and the system clipboard.
- `task` runs `lsg.cycleTask` at the cursor, or with a line range from the start of its first line to the start of the line after its last.
- `priority {A,B,C}` runs `lsg.setPriority` with the letter, at the cursor or with a line range.

A subcommand in a buffer with no `logseq_gardener` client SHALL say so and do nothing. A subcommand whose server command the client's `executeCommandProvider` lacks SHALL say that the running `lsg` is too old for it.

#### Scenario: Open a journal without a file

- **WHEN** `:Lsg journal 2026-01-04` runs in the fixture Logseq graph
- **THEN** the current buffer is `journals/2026_01_04.md`, and the Logseq graph holds no such file

#### Scenario: `:Lsg page` with no name

- **WHEN** a user types `:Lsg page` and presses Enter
- **THEN** the command line reads `:Lsg page `, and no prompt opens

#### Scenario: Complete the subcommands

- **WHEN** a user types `:Lsg ` and presses Tab
- **THEN** the completion lists `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task` and `priority`

#### Scenario: Outside a Logseq graph

- **WHEN** `:Lsg task` runs in a Markdown file outside a Logseq graph
- **THEN** Neovim shows a warning that `lsg lsp` is not attached to the buffer, and the buffer is unchanged

#### Scenario: An older lsg

- **WHEN** `:Lsg unlinked` runs with a server whose `executeCommandProvider` lacks `lsg.unlinkedReferences`
- **THEN** Neovim shows a warning that the running `lsg` lacks `lsg.unlinkedReferences`

### Requirement: Complete page names in blink.cmp's command line

`lazy.lua`'s optional spec for `saghen/blink.cmp` SHALL override the completion request of blink.cmp's command-line source. The plugin SHALL answer that request itself on a command line that holds `:Lsg page`, a space and a name. On that line, when the current buffer's `logseq_gardener` client offers `lsg.pageNames`, the plugin SHALL ask `lsg.pageNames` for the whole name typed before the cursor, list each name the server returns in the server's order, replace the whole typed name with the chosen one, and mark the list incomplete so blink.cmp asks again on the next keystroke. Any other command line, or a buffer without such a client, SHALL get blink.cmp's own completion.

lsg's language server chooses which page names to return for `lsg.pageNames`, and in what order, following Logseq 0.10.15's page search, and the language server's requirements cover each kind of page Logseq shows, such as aliases, journals and pages that only a link names. The plugin changes only how blink.cmp asks for those names and shows them, so the cases here are the ones the editor affects: a namespace with more names than the server returns, a name with a space, and a name typed in another letter case.

#### Scenario: A name past the first 100 in its namespace

- **WHEN** a Logseq graph has more than 100 pages under `Person/` whose names sort before `Person/Tiago Forte`, and the user types `:Lsg page Person/Tiago` one character at a time
- **THEN** blink.cmp's menu lists `Person/Tiago Forte` first

#### Scenario: Press `\p` and type `Person/Tiago`

- **WHEN** the user presses `\p` in that graph and types `Person/Tiago`
- **THEN** blink.cmp's menu lists `Person/Tiago Forte` first

#### Scenario: `:Lsg page` with no name, then `Person/Tiago`

- **WHEN** the user types `:Lsg page`, presses Enter and types `Person/Tiago`, in a Logseq graph with more than 100 pages under `Person/` whose names sort before `Person/Tiago Forte`
- **THEN** blink.cmp's menu lists `Person/Tiago Forte` first

#### Scenario: A name without its namespace

- **WHEN** the user types `:Lsg page Tiago`
- **THEN** blink.cmp's menu lists `Person/Tiago Forte` first

#### Scenario: Another letter case and a space

- **WHEN** the user types `:Lsg page person/tiago f` and accepts the first item
- **THEN** the command line reads `Lsg page Person/Tiago Forte`

#### Scenario: Other command lines

- **WHEN** the user types `:Lsg pa`
- **THEN** blink.cmp's menu lists `page`, from blink.cmp's own source

### Requirement: Check the plugin inside LazyVim

`mise run nvim:lazyvim-check` SHALL start LazyVim at a pinned commit in a temporary config folder with the `lang.markdown` extra, blink.cmp, the install spec loading the plugin from the checkout and a second spec that gives nvim-lspconfig an `init`, open a page of a copy of the fixture Logseq graph, and fail unless the client attaches, `\jj` opens today's journal, `<Tab>` in insert mode indents a block with its children, the window folds with `vim.lsp.foldexpr()`, and saving the unchanged page leaves its file unchanged. It SHALL also fail unless the page of a Logseq graph has no `marksman` client, a Markdown file beside the Logseq graph has a `marksman` client, nvim-lint's `condition` for `markdownlint-cli2` is false for the page of a Logseq graph and true for the file beside it, no default key meets a LazyVim key, and blink.cmp's menu lists `Person/Tiago Forte` first, in a copy of the fixture Logseq graph with more than 100 pages under `Person/` whose names sort before `Person/Tiago Forte`, after each of `:Lsg page Person/Tiago`, `:Lsg page Tiago`, `:Lsg page person/tiago f`, `\p` followed by `Person/Tiago`, and `:Lsg page` with no name, Enter and `Person/Tiago`. The task SHALL read the plugin's `lazy.lua` from the checkout on each run, whatever lazy.nvim cached before. CI SHALL run the task.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run nvim:lazyvim-check`
- **THEN** the task reports each check and exits with status 0

#### Scenario: Another init replaces the plugin's setup

- **WHEN** a change makes the plugin's keys depend on nvim-lspconfig's `init`
- **THEN** the task fails

#### Scenario: Marksman starts in a Logseq graph

- **WHEN** a change removes the plugin's `root_dir` for `marksman`
- **THEN** the task fails and says that Marksman attached to the page of a Logseq graph

#### Scenario: blink.cmp completes `Person/Tiago` from lsg's names for `Person/`

- **WHEN** a change lets blink.cmp complete `:Lsg page Person/Tiago` from the names lsg gives for `Person/`
- **THEN** the task fails and names the item the menu listed first
