## ADDED Requirements

### Requirement: Zoom into a block and out again

Logseq 0.10.15 shows only a block and its children when a person clicks the block's bullet or presses `alt+right`, below a breadcrumb of the page and the block's parents, and `alt+left` zooms out to the parent block, or to the page from a top-level block, keeping the cursor on the same block ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1188-L1220), [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L349-L353)).

`:Lsg zoom`, and `<localleader>z`, SHALL show in the current window only the block whose lines hold the cursor, with its children. The window SHALL fold the lines above the block into one closed fold whose text names the page and the block's parents, from the page down, and the lines below the block into another. Inside the block, the server's folds SHALL keep working, and each child block with a `collapsed:: true` line SHALL stay folded. The zoomed block itself SHALL show its children even when it writes `collapsed:: true`, as Logseq keeps a zoomed block's fold apart from its `collapsed::` ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2774-L2836)). `:Lsg zoom` in a zoomed window SHALL zoom into the block under the cursor.

`:Lsg zoom out`, and `<localleader>Z`, SHALL zoom the window out to the zoomed block's parent block, and from a top-level block to the whole page with the window's usual fold options. Neither command SHALL move the cursor or change the page. The zoom SHALL belong to the window, so another window on the same page shows the whole page.

Inside a zoom, the fold keys of `Fold keys write the fold to the page` SHALL write `collapsed::` only for the zoomed block's descendants, and SHALL leave the lines outside the zoom folded after they run, `zR` included. A click in the fold column, or in a status column that folds, on a fold outside the zoom SHALL write nothing and SHALL leave that fold closed. Above the page's first block, `:Lsg zoom` SHALL say that the cursor is above the first block and change nothing.

#### Scenario: Zoom into a nested block

- **WHEN** the cursor is on `- Peel four` in the fixture's `pages/Recipes.md` and the user types `\z`
- **THEN** the window shows `- Peel four` and its child, the lines above them sit in one closed fold whose text starts `Recipes › Apple cake`, and the lines below them sit in another

#### Scenario: Zoom out one level, then to the page

- **WHEN** the user types `\Z` in the window zoomed into `- Peel four`, and `\Z` again
- **THEN** the window first shows `- Apple cake` with its children, then the whole page, and the page's text is unchanged

#### Scenario: Fold keys inside a zoom

- **WHEN** the window is zoomed into `- Apple cake`, whose next sibling `- Pear tart` has children, and the user types `zc` on `- Peel four`, then `zo`, then `zR`
- **THEN** `zc` writes `collapsed:: true` under `- Peel four` only, `zo` removes it, and after `zR` the lines outside the zoom are still folded

#### Scenario: A click on a fold outside the zoom

- **WHEN** the window is zoomed into `- Peel four` and the user clicks the fold column on the folded line below it
- **THEN** the fold stays closed and the page is unchanged

#### Scenario: A collapsed block in the zoom

- **WHEN** `- Pear tart` has a `collapsed:: true` line and `:Lsg zoom` runs with the cursor on that line
- **THEN** the window zooms into `- Pear tart` and shows its children, `zc` and `zo` on `- Pear tart` leave its `collapsed:: true` line as it is, and `:Lsg zoom out` shows the whole page with `- Pear tart` folded

## MODIFIED Requirements

### Requirement: The Lsg command

`:Lsg` SHALL take the subcommands `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task`, `priority`, `heading`, `image`, `preview` and `zoom`, and `:Lsg <Tab>` SHALL list them. `:Lsg` SHALL take a line range, which only `ref`, `embed`, `task`, `priority` and `heading` use. Each SHALL run its server command in the current buffer's `logseq_gardener` client:

- `journal [day]` runs `lsg.openJournal` with the day, `today` when none is given, and the current buffer's URI. The day is `today`, `tomorrow`, `yesterday`, `next`, `previous` or a date.
- `page [name]` runs `lsg.openPage` with the name. With no name, it types `:Lsg page ` on the command line, as `<localleader>p` does, and the person types the name there. The command line completes names with the server's `lsg.pageNames` answer for the text typed so far.
- `hierarchy` runs `lsg.namespacePages` with the current buffer's URI, offers the answer with `vim.ui.select`, marking a page without a file `(no file)`, and opens the page picked.
- `status` sends `lsg/status` and shows the Logseq graph root, the number of pages and the server's version.
- `unlinked` runs `lsg.unlinkedReferences` with the current buffer's URI and puts the answer in the quickfix list, or says there are none.
- `ref` and `embed` run `lsg.blockReference` at the cursor, or with a line range, and put the reference, or the embed, in the unnamed register and the system clipboard. For a range, the unnamed register holds the references as whole lines and the embeds as characters.
- `task` runs `lsg.cycleTask` at the cursor, or with a line range from the start of its first line to the start of the line after its last.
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
- **THEN** the completion lists `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task`, `priority`, `heading`, `image`, `preview` and `zoom`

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
| `<localleader>u` | normal | `:Lsg unlinked` |
| `<localleader>yr` | normal, visual | `:Lsg ref` |
| `<localleader>ye` | normal, visual | `:Lsg embed` |
| `<localleader>yl` | normal | copies the link under the cursor as a reference |
| `<localleader>l` | normal | shows the menu of actions on the link under the cursor |
| `ir`, `ar` | operator-pending, visual | select the link under the cursor |
| `iO`, `aO` | operator-pending, visual | select the Logseq block under the cursor alone, or with its children |
| `<localleader>t` | normal, visual | `:Lsg task` |
| `<localleader>a`, `<localleader>b`, `<localleader>c` | normal, visual | `:Lsg priority A`, `B`, `C` |
| `<localleader>H` | normal, visual | `:Lsg heading`, which asks for the heading; with a count from 1 to 6, `:Lsg heading` with that level |
| `<localleader>i` | normal | `:Lsg image` |
| `<localleader>v` | normal | `:Lsg preview` |
| `<localleader>z` | normal | `:Lsg zoom` |
| `<localleader>Z` | normal | `:Lsg zoom out` |

When which-key is installed, the plugin SHALL name the group at `<localleader>` `logseq` and the group at `<localleader>j` `journal` and the group at `<localleader>y` `copy` in that buffer. The description of `<localleader>t` SHALL name the task markers of both of Logseq's workflows, `TODO` or `LATER`, `DOING` or `NOW`, and `DONE`, so it is true whichever workflow `:preferred-workflow` sets and a search for "todo" or "task" in LazyVim's keymap picker finds the key. The option `keys` SHALL map each action name to a key, and `false` SHALL leave that key unset. A buffer without the client SHALL have none of these keys.

In visual mode, `<localleader>yr`, `<localleader>ye` and `<localleader>H` SHALL act on the lines of the selection, as `<localleader>t` does.

#### Scenario: Keys in a Logseq page

- **WHEN** the client attaches to `pages/Recipes.md` in LazyVim, whose `maplocalleader` is `\`
- **THEN** `\jj`, `\t`, `]j`, `\i` and `\v` are mapped in that buffer, with the descriptions `Today's journal`, `Next task state (TODO/LATER, DOING/NOW, DONE)`, `Next journal`, `Paste clipboard image` and `View page in browser`

#### Scenario: Change and remove keys

- **WHEN** `setup` runs with `keys = { journal_today = "<localleader>d", task = false }`
- **THEN** a Logseq graph buffer maps `\d` to today's journal, and leaves `\jj` and `\t` unmapped

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** Neovim opens a Markdown file outside a Logseq graph
- **THEN** `\jj` is unmapped in that buffer

#### Scenario: Set a heading on a selection

- **WHEN** the user selects `- Ideas` and the block under it with `Vj` and types `3\H`
- **THEN** both blocks start with `### `, in one undo step
