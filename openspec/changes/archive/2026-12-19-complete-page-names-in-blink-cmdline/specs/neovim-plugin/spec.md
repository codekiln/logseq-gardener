## ADDED Requirements

### Requirement: Complete page names in blink.cmp's command line

`lazy.lua`'s optional spec for `saghen/blink.cmp` SHALL override the completion request of blink.cmp's command-line source. The plugin SHALL answer that request itself on a command line that holds `:Lsg page`, a space and a name, and in the Neovim `input()` prompt that `:Lsg page` opens when no name follows it and no plugin such as Snacks has replaced `vim.ui.input`. On those lines, when the current buffer's `logseq_gardener` client offers `lsg.pageNames`, the plugin SHALL ask `lsg.pageNames` for the whole name typed before the cursor, list each name the server returns in the server's order, replace the whole typed name with the chosen one, and mark the list incomplete so blink.cmp asks again on the next keystroke. Any other command line, or a buffer without such a client, SHALL get blink.cmp's own completion.

lsg's language server chooses which page names to return for `lsg.pageNames`, and in what order, following Logseq 0.10.15's page search, and the language server's requirements cover each kind of page Logseq shows, such as aliases, journals and pages that only a link names. The plugin changes only how blink.cmp asks for those names and shows them, so the cases here are the ones the editor affects: a namespace with more names than the server returns, a name with a space, and a name typed in another letter case.

#### Scenario: A name past the first 100 in its namespace

- **WHEN** a Logseq graph has more than 100 pages under `Person/` whose names sort before `Person/Tiago Forte`, and the user types `:Lsg page Person/Tiago` one character at a time
- **THEN** blink.cmp's menu lists `Person/Tiago Forte` first

#### Scenario: Press `\p` and type `Person/Tiago`

- **WHEN** the user presses `\p` in that graph and types `Person/Tiago`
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

## MODIFIED Requirements

### Requirement: Check the plugin inside LazyVim

`mise run nvim:lazyvim-check` SHALL start LazyVim at a pinned commit in a temporary config folder with the `lang.markdown` extra, blink.cmp, the install spec loading the plugin from the checkout and a second spec that gives nvim-lspconfig an `init`, open a page of a copy of the fixture Logseq graph, and fail unless the client attaches, `\jj` opens today's journal, `<Tab>` in insert mode indents a block with its children, the window folds with `vim.lsp.foldexpr()`, and saving the unchanged page leaves its file unchanged. It SHALL also fail unless the page of a Logseq graph has no `marksman` client, a Markdown file beside the Logseq graph has a `marksman` client, nvim-lint's `condition` for `markdownlint-cli2` is false for the page of a Logseq graph and true for the file beside it, no default key meets a LazyVim key, and blink.cmp's menu lists `Person/Tiago Forte` first, in a copy of the fixture Logseq graph with more than 100 pages under `Person/` whose names sort before `Person/Tiago Forte`, after each of `:Lsg page Person/Tiago`, `:Lsg page Tiago`, `:Lsg page person/tiago f`, and `\p` followed by `Person/Tiago`. The task SHALL read the plugin's `lazy.lua` from the checkout on each run, whatever lazy.nvim cached before. CI SHALL run the task.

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
