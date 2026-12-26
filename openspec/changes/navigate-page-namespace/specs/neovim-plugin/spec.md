## MODIFIED Requirements

### Requirement: The Lsg command

`:Lsg` SHALL take the subcommands `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task`, `done`, `priority`, `heading`, `image`, `preview`, `zoom` and `name`, and `:Lsg <Tab>` SHALL list them. `:Lsg` SHALL take a line range, which only `ref`, `embed`, `task`, `done`, `priority` and `heading` use. Each SHALL run its server command in the current buffer's `logseq_gardener` client:

- `journal [day]` runs `lsg.openJournal` with the day, `today` when none is given, and the current buffer's URI. The day is `today`, `tomorrow`, `yesterday`, `next`, `previous` or a date.
- `page [name]` runs `lsg.openPage` with the name. With no name, it types `:Lsg page ` on the command line, as `<localleader>p` does, and the person types the name there. The command line completes names with the server's `lsg.pageNames` answer for the text typed so far.
- `hierarchy` runs `lsg.namespace` with the current buffer, offers the page's parent and the pages directly under it with `vim.ui.select`, as the requirement "Walk the page's namespace" says, and opens the page picked.
- `name` copies the current page's full title, as the requirement "Copy the page's full name" says.
- `status` sends `lsg/status` and shows the Logseq graph root, the number of pages and the server's version.
- `unlinked` runs `lsg.unlinkedReferences` with the current buffer's URI and puts the answer in the quickfix list, or says there are none.
- `ref` and `embed` run `lsg.blockReference` at the cursor, or with a line range, and put the reference, or the embed, in the unnamed register and the system clipboard. For a range, the unnamed register holds the references as whole lines and the embeds as characters.
- `task` runs `lsg.cycleTask` at the cursor, or with a line range from the start of its first line to the start of the line after its last.
- `done` runs `lsg.toggleTaskDone` at the cursor, or with a line range as `task` does.
- `priority {A,B,C}` runs `lsg.setPriority` with the letter, at the cursor or with a line range.
- `heading [1-6|auto|none]` runs `lsg.setHeading` with the heading, at the cursor or with a line range. With no heading, it asks for one with `vim.ui.select`, which lists `H1` to `H6`, `Auto` and `None`, as Logseq's heading menu does.
- `image` runs `lsg.assetLink` and pastes the clipboard's image, as `Paste the clipboard's image into the page` says.
- `preview` needs no server command: it opens the current page in a browser with `lsg preview`, as the requirement `Open the current page from Neovim` of `live-page-preview` says.
- `zoom [in|out]` zooms the current window into the block under the cursor, or out of it, as `Zoom into a block and out again` says. It runs no server command.

Any other subcommand in a buffer with no `logseq_gardener` client SHALL say so and do nothing. A subcommand whose server command the client's `executeCommandProvider` lacks SHALL say that the running `lsg` is too old for it.

#### Scenario: Open a journal without a file

- **WHEN** `:Lsg journal 2026-01-04` runs in the fixture Logseq graph
- **THEN** the current buffer is `journals/2026_01_04.md`, and the Logseq graph holds no such file

#### Scenario: `:Lsg page` with no name

- **WHEN** a user types `:Lsg page` and presses Enter
- **THEN** the command line reads `:Lsg page `, and no prompt opens

#### Scenario: Complete the subcommands

- **WHEN** a user types `:Lsg ` and presses Tab
- **THEN** the completion lists `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task`, `done`, `priority`, `heading`, `image`, `preview`, `zoom` and `name`

#### Scenario: Outside a Logseq graph

- **WHEN** `:Lsg task` runs in a Markdown file outside a Logseq graph
- **THEN** Neovim shows a warning that `lsg lsp` is not attached to the buffer, and the buffer is unchanged

#### Scenario: An older lsg

- **WHEN** `:Lsg unlinked` runs with a server whose `executeCommandProvider` lacks `lsg.unlinkedReferences`
- **THEN** Neovim shows a warning that the running `lsg` lacks `lsg.unlinkedReferences`

### Requirement: Default keys in a Logseq graph buffer

When the `logseq_gardener` client attaches to a buffer, the plugin SHALL set these buffer-local keys, each with a description that which-key shows:

| Key | Mode | Runs |
| --- | --- | --- |
| `<localleader>jj` | normal | `:Lsg journal today` |
| `<localleader>jt` | normal | `:Lsg journal tomorrow` |
| `<localleader>jy` | normal | `:Lsg journal yesterday` |
| `]j` | normal | `:Lsg journal next` |
| `[j` | normal | `:Lsg journal previous` |
| `<localleader>p` | normal | types `:Lsg page ` |
| `<localleader>P` | normal | types `:Lsg page ` and the current page's namespace |
| `<localleader>h` | normal | `:Lsg hierarchy` |
| `<localleader>yp` | normal | `:Lsg name` |
| `<leader>uB` | normal | the `lsg_winbar` switch |
| `<localleader>u` | normal | `:Lsg unlinked` |
| `<localleader>yr` | normal, visual | `:Lsg ref` |
| `<localleader>ye` | normal, visual | `:Lsg embed` |
| `<localleader>yl` | normal | copies the link under the cursor as a reference |
| `<localleader>l` | normal | shows the menu of actions on the link under the cursor |
| `ir`, `ar` | operator-pending, visual | select the link under the cursor |
| `iO`, `aO` | operator-pending, visual | select the Logseq block under the cursor alone, or with its children |
| `<localleader>t` | normal, visual | `:Lsg task` |
| `<localleader>d` | normal, visual | `:Lsg done` |
| `<localleader>a`, `<localleader>b`, `<localleader>c` | normal, visual | `:Lsg priority A`, `B`, `C` |
| `<localleader>H` | normal, visual | `:Lsg heading`, which asks for the heading; with a count from 1 to 6, `:Lsg heading` with that level |
| `<localleader>i` | normal | `:Lsg image` |
| `<localleader>v` | normal | `:Lsg preview` |
| `<localleader>z` | normal | `:Lsg zoom` |
| `<localleader>Z` | normal | `:Lsg zoom out` |

When which-key is installed, the plugin SHALL name the group at `<localleader>` `logseq` and the group at `<localleader>j` `journal` and the group at `<localleader>y` `copy` in that buffer. The description of `<localleader>t` SHALL name the task markers of both of Logseq's workflows, `TODO` or `LATER`, `DOING` or `NOW`, and `DONE`, so it is true whichever workflow `:preferred-workflow` sets and a search for "todo" or "task" in LazyVim's keymap picker finds the key. The option `keys` SHALL map each action name to a key, and `false` SHALL leave that key unset. A buffer without the client SHALL have none of these keys.

In visual mode, `<localleader>yr`, `<localleader>ye`, `<localleader>d` and `<localleader>H` SHALL act on the lines of the selection, as `<localleader>t` does.

#### Scenario: Keys in a Logseq page

- **WHEN** the client attaches to `pages/Recipes.md` in LazyVim, whose `maplocalleader` is `\`
- **THEN** `\jj`, `\t`, `\d`, `]j`, `\i` and `\v` are mapped in that buffer, with the descriptions `Today's journal`, `Next task state (TODO/LATER, DOING/NOW, DONE)`, `Check or uncheck task (DONE)`, `Next journal`, `Paste clipboard image` and `View page in browser`

#### Scenario: Change and remove keys

- **WHEN** `setup` runs with `keys = { journal_today = "<localleader>T", task = false }`
- **THEN** a Logseq graph buffer maps `\T` to today's journal, and leaves `\jj` and `\t` unmapped

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** Neovim opens a Markdown file outside a Logseq graph
- **THEN** `\jj` is unmapped in that buffer

#### Scenario: Set a heading on a selection

- **WHEN** the user selects `- Ideas` and the block under it with `Vj` and types `3\H`
- **THEN** both blocks start with `### `, in one undo step

## ADDED Requirements

### Requirement: Show the page's name on the window's top line

In a window that shows a Logseq graph buffer with a title, the plugin SHALL set the window-local `winbar` to the page's full title, with ` / ` between the parts of a namespaced name, so the name stays in view while the buffer scrolls. When the window is too narrow for the whole title, it SHALL drop parts from the front and show `…` before the rest, keeping the last part whole. It SHALL leave a `winbar` that another plugin set, and SHALL clear its own when a buffer outside the garden takes the window. `require("lsg").setup({ winbar = false })` and the `Snacks.toggle` with id `lsg_winbar` SHALL turn the line off.

#### Scenario: A nested page keeps its name in view

- **WHEN** `pages/lsg___How-To___Run-a-Release.md` is open in a wide window and the cursor moves to the last line
- **THEN** the window's top line reads `lsg / How-To / Run-a-Release`

#### Scenario: A narrow window keeps the page's own name

- **WHEN** the same page is open in a window too narrow for the whole title
- **THEN** the top line begins with `…` and ends with `Run-a-Release`

#### Scenario: Another plugin's top line stays

- **WHEN** a window's `winbar` was set by another plugin before a garden buffer enters it
- **THEN** the window's `winbar` is unchanged

#### Scenario: The switch turns the line off

- **WHEN** `<leader>uB` is pressed in a garden buffer
- **THEN** each garden window's top line is cleared, and pressing it again shows the name

### Requirement: Walk the page's namespace

`:Lsg hierarchy` and its key SHALL offer, with `vim.ui.select` and the page's full title as the prompt, the page's parent first, marked `↑`, when the page has one, and then the pages directly under it, each with the number of pages below it when that number is not zero. Picking a page with a file SHALL open it. Picking a page without a file that has pages under it SHALL offer that page's own parent and children in the same way and SHALL create no file. Picking a page without a file and with nothing under it SHALL open it, as `:Lsg page` does. On a page with no parent and nothing under it, the command SHALL say `No pages above or under this page`. The code lens on a namespace page SHALL keep offering every page under the page, as its count says.

#### Scenario: Go up a level

- **WHEN** `:Lsg hierarchy` runs in `pages/Fruit___Apple.md` of the fixture garden and the `↑ Fruit` entry is picked
- **THEN** `pages/Fruit.md` opens

#### Scenario: Go down through a namespace with no file

- **WHEN** only links name `Fruit/Citrus/Lemon`, `:Lsg hierarchy` runs in `pages/Fruit.md`, and `Fruit/Citrus` is picked
- **THEN** the picker offers `↑ Fruit` and `Fruit/Citrus/Lemon`, and no file for `Fruit/Citrus` exists

#### Scenario: A name in another letter case

- **WHEN** a link names `fruit/apple/Gala` and the page with a file is titled `Fruit/Apple`
- **THEN** `:Lsg hierarchy` in `pages/Fruit___Apple.md` offers `Fruit/Apple/Gala`

#### Scenario: A journal

- **WHEN** `:Lsg hierarchy` runs in a journal
- **THEN** the command says `No pages above or under this page`

#### Scenario: The heading outline keeps its keys

- **WHEN** the namespace keys are set in a garden buffer
- **THEN** LazyVim's symbol and outline keys still list the page's headings

### Requirement: Copy the page's full name

`:Lsg name` and its key SHALL copy the current page's full title, as the page's `title::` or file name gives it, to the unnamed register, and to the `+` register when Neovim has a clipboard, even when the top line shows the title shortened.

#### Scenario: Copy a nested name

- **WHEN** `\yp` is pressed in `pages/lsg___How-To___Run-a-Release.md` in a narrow window
- **THEN** the unnamed register holds `lsg/How-To/Run-a-Release`
