# neovim-plugin Specification

## Purpose

Install lsg in Neovim as a lazy.nvim or LazyVim plugin, so one install spec starts `lsg lsp` in a Logseq graph and turns on the `:Lsg` command, the default keys, folding, block reference text, highlights and Logseq's outline keys, each of which an option can change.
## Requirements
### Requirement: Install with one lazy.nvim spec

The repository root SHALL be a Neovim plugin: `lua/lsg/` holds its modules, `plugin/lsg.lua` defines the `:Lsg` command, `lazy.lua` holds the plugin's own lazy.nvim specs, and `build.lua` downloads the `lsg` of the plugin's release. The lazy.nvim spec `{ "codekiln/logseq-gardener", version = "*", opts = {} }` SHALL install the plugin and its `lsg`, and call `require("lsg").setup({})`. `setup` SHALL register every feature. `lua/` SHALL hold one top-level module, `lsg`, so lazy.nvim finds `setup` without a `main` field. The plugin SHALL run on Neovim 0.12 and newer and SHALL need no other plugin.

#### Scenario: Install in LazyVim

- **WHEN** a LazyVim config holds the install spec and Neovim opens a page of a Logseq graph
- **THEN** the `logseq_gardener` client attaches to the buffer and `\jj` opens today's journal

#### Scenario: Install without lazy.nvim

- **WHEN** a config installs the repository with `vim.pack.add` and calls `require("lsg").setup()`
- **THEN** Neovim behaves as it does with the lazy.nvim spec

### Requirement: Start the server in a Logseq graph

`setup` SHALL configure the server `logseq_gardener` with `vim.lsp.config`, running `lsg lsp` with the `lsg` that "Run the lsg of the plugin's own release" chooses, for `markdown` buffers whose folder or a folder above it holds `logseq/config.edn`, and SHALL enable it with `vim.lsp.enable`. The option `cmd` SHALL replace the command. The plugin SHALL leave nvim-lspconfig's spec unchanged, and SHALL put each of its autocommands in the augroup `lsg`, which `setup` clears.

#### Scenario: A page of a Logseq graph

- **WHEN** Neovim opens `pages/Recipes.md` in the fixture Logseq graph
- **THEN** a `logseq_gardener` client attaches with the Logseq graph's root as its root

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** Neovim opens a Markdown file in a folder with no `logseq/config.edn` at or above it
- **THEN** no `logseq_gardener` client attaches

#### Scenario: Another spec gives nvim-lspconfig an init

- **WHEN** a LazyVim config holds the install spec and a second spec `{ "neovim/nvim-lspconfig", init = function() end }`
- **THEN** the client attaches to a Logseq page and the plugin's keys exist in that buffer

### Requirement: Run the lsg of the plugin's own release

`setup` SHALL choose the command that starts `lsg lsp` once, taking the first of these that applies: the `cmd` option when the config sets it; `target/release/lsg` in the plugin's folder when that file exists; the `lsg` downloaded for the plugin's release, at `stdpath("data")/lsg/bin/vX.Y.Z/lsg`, where `X.Y.Z` is `version` in the plugin's `Cargo.toml`; and, when the platform has no prebuilt `lsg` or the download failed, the `lsg` on `PATH`, or with none on `PATH` the newest `lsg` downloaded for an earlier release. `lsg preview` SHALL run the same `lsg`. The `cmd` option SHALL default to unset.

#### Scenario: The plugin's release is downloaded

- **WHEN** the plugin's `Cargo.toml` says `0.0.210`, `stdpath("data")/lsg/bin/v0.0.210/lsg` exists, the plugin's folder has no `target/release/lsg`, the config sets no `cmd`, and the `lsg` on `PATH` is `0.0.205`
- **THEN** the `logseq_gardener` client runs `stdpath("data")/lsg/bin/v0.0.210/lsg lsp`

#### Scenario: The config sets cmd

- **WHEN** the config sets `cmd = { "lsg", "lsp" }`
- **THEN** the client runs the `lsg` on `PATH`, and the plugin downloads nothing

#### Scenario: A checkout with its own build

- **WHEN** the plugin's folder holds `target/release/lsg` and the config sets no `cmd`
- **THEN** the client runs that `lsg`, and the plugin downloads nothing

#### Scenario: A platform without a prebuilt lsg

- **WHEN** Neovim runs on Linux on ARM and the config sets no `cmd`
- **THEN** the client runs the `lsg` on `PATH`, and the plugin downloads nothing

### Requirement: Download the lsg of the plugin's release

The plugin SHALL download `logseq-gardener-<target>.tar.xz`, or `.zip` on Windows, and its `.sha256` from the GitHub release `vX.Y.Z` of `codekiln/logseq-gardener`, for the cargo-dist target of the platform: `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-apple-darwin` or `x86_64-pc-windows-msvc`. It SHALL refuse an archive whose SHA-256 differs from the `.sha256`, or whose SHA-256 it can't compute, and keep nothing from it. It SHALL unpack the archive's `lsg` into a temporary folder in `stdpath("data")/lsg/bin/` and rename that folder to `vX.Y.Z`, and then remove every release folder there but the two newest.

lazy.nvim SHALL run the download after it installs or updates the plugin, through `build.lua` at the plugin's root, so `:Lazy` then `U` updates the plugin and its `lsg` together. The build SHALL fail with the reason when the download fails. When `setup` finds no `lsg` for the release and the platform has a prebuilt one, it SHALL download it in the background, say so with `vim.notify`, and enable the server when the download ends, so a page already open gets its client. When that download fails, `setup` SHALL warn once, naming `:checkhealth lsg`, and run the fallback `lsg`.

#### Scenario: lazy.nvim updates the plugin

- **WHEN** `:Lazy` then `U` moves the plugin from `v0.0.209` to `v0.0.210`
- **THEN** `build.lua` downloads the `v0.0.210` archive, checks its checksum, and leaves `stdpath("data")/lsg/bin/v0.0.210/lsg`

#### Scenario: A checksum that differs

- **WHEN** the downloaded archive's SHA-256 differs from its `.sha256`
- **THEN** the download fails with a message that names the checksum, and `stdpath("data")/lsg/bin/` gains no release folder

#### Scenario: A plugin manager without a build step

- **WHEN** `vim.pack.add` installs the plugin at `v0.0.210`, the config calls `setup()` and Neovim opens a page of a Logseq graph
- **THEN** the plugin downloads the `v0.0.210` `lsg` in the background, and the `logseq_gardener` client attaches to the page once it ends

#### Scenario: Offline

- **WHEN** the download fails because the network is down, and the `lsg` on `PATH` is `0.0.205`
- **THEN** Neovim warns once that it runs the `lsg` on `PATH`, naming `:checkhealth lsg`, the client runs that `lsg`, and the next Neovim to start tries the download again

#### Scenario: Older downloads

- **WHEN** `stdpath("data")/lsg/bin/` holds `v0.0.208` and `v0.0.209`, and the plugin downloads `v0.0.210`
- **THEN** the folder holds `v0.0.209` and `v0.0.210`

### Requirement: The Lsg command

`:Lsg` SHALL take the subcommands `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task`, `done`, `switch`, `priority`, `heading`, `image`, `preview`, `zoom`, `name` and `move`, and `:Lsg <Tab>` SHALL list them. `:Lsg` SHALL take a line range, which only `ref`, `embed`, `task`, `done`, `switch`, `priority`, `heading` and `move` use. Each SHALL run its server command in the current buffer's `logseq_gardener` client:

- `journal [day]` runs `lsg.openJournal` with the day, `today` when none is given, and the current buffer's URI. The day is `today`, `tomorrow`, `yesterday`, `next`, `previous` or a date.
- `page [name]` runs `lsg.openPage` with the name. With no name, it types `:Lsg page ` on the command line, as `<localleader>p` does, and the person types the name there. The command line completes names with the server's `lsg.pageNames` answer for the text typed so far.
- `hierarchy` runs `lsg.namespace` with the current buffer, offers the page's parent and the pages directly under it with `vim.ui.select`, as the requirement "Walk the page's namespace" says, and opens the page picked.
- `name` copies the current page's full title, as the requirement "Copy the page's full name" says.
- `move [page]` runs `lsg.moveBlocks` with the page, at the cursor or with a line range, as `Move a block to another page` says. With no page, it types `:Lsg move ` on the command line, keeping the range, and the command line completes page names as it does for `page`.
- `status` sends `lsg/status` and shows the Logseq graph root, the number of pages and the server's version.
- `unlinked` runs `lsg.unlinkedReferences` with the current buffer's URI and puts the answer in the quickfix list, or says there are none.
- `ref` and `embed` run `lsg.blockReference` at the cursor, or with a line range, and put the reference, or the embed, in the unnamed register and the system clipboard. For a range, the unnamed register holds the references as whole lines and the embeds as characters.
- `task` runs `lsg.cycleTask` at the cursor, or with a line range from the start of its first line to the start of the line after its last.
- `done` runs `lsg.toggleTaskDone` at the cursor, or with a line range as `task` does.
- `switch` runs `lsg.switchTask` at the cursor, or with a line range as `task` does.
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
- **THEN** the completion lists `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task`, `done`, `switch`, `priority`, `heading`, `image`, `preview`, `zoom`, `name` and `move`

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
| `<leader>uR` | normal | the `lsg_picker_names` switch |
| `<localleader>u` | normal | `:Lsg unlinked` |
| `<localleader>yr` | normal, visual | `:Lsg ref` |
| `<localleader>ye` | normal, visual | `:Lsg embed` |
| `<localleader>yl` | normal | copies the link under the cursor as a reference |
| `<localleader>l` | normal | shows the menu of actions on the link under the cursor |
| `ir`, `ar` | operator-pending, visual | select the link under the cursor |
| `iO`, `aO` | operator-pending, visual | select the Logseq block under the cursor alone, or with its children |
| `<localleader>t` | normal, visual | `:Lsg task` |
| `<localleader>d` | normal, visual | `:Lsg done` |
| `<localleader>T` | normal, visual | `:Lsg switch` |
| `<localleader>a`, `<localleader>b`, `<localleader>c` | normal, visual | `:Lsg priority A`, `B`, `C` |
| `<localleader>H` | normal, visual | `:Lsg heading`, which asks for the heading; with a count from 1 to 6, `:Lsg heading` with that level |
| `<localleader>i` | normal | `:Lsg image` |
| `<localleader>v` | normal | `:Lsg preview` |
| `<localleader>z` | normal | `:Lsg zoom` |
| `<localleader>Z` | normal | `:Lsg zoom out` |
| `<localleader>m` | normal, visual | types `:Lsg move `, with the selection's range in visual mode |

When which-key is installed, the plugin SHALL name the group at `<localleader>` `logseq` and the group at `<localleader>j` `journal` and the group at `<localleader>y` `copy` in that buffer. The description of `<localleader>t` SHALL name the task markers of both of Logseq's workflows, `TODO` or `LATER`, `DOING` or `NOW`, and `DONE`, so it is true whichever workflow `:preferred-workflow` sets and a search for "todo" or "task" in LazyVim's keymap picker finds the key. The option `keys` SHALL map each action name to a key, and `false` SHALL leave that key unset. A buffer without the client SHALL have none of these keys.

In visual mode, `<localleader>yr`, `<localleader>ye`, `<localleader>d`, `<localleader>T`, `<localleader>H` and `<localleader>m` SHALL act on the lines of the selection, as `<localleader>t` does.

#### Scenario: Keys in a Logseq page

- **WHEN** the client attaches to `pages/Recipes.md` in LazyVim, whose `maplocalleader` is `\`
- **THEN** `\jj`, `\t`, `\d`, `\T`, `]j`, `\i` and `\v` are mapped in that buffer, with the descriptions `Today's journal`, `Next task state (TODO/LATER, DOING/NOW, DONE)`, `Check or uncheck task (DONE)`, `Switch task started (TODO/DOING, LATER/NOW)`, `Next journal`, `Paste clipboard image` and `View page in browser`

#### Scenario: Change and remove keys

- **WHEN** `setup` runs with `keys = { journal_today = "<localleader>J", task = false }`
- **THEN** a Logseq graph buffer maps `\J` to today's journal, and leaves `\jj` and `\t` unmapped

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** Neovim opens a Markdown file outside a Logseq graph
- **THEN** `\jj` is unmapped in that buffer

#### Scenario: Set a heading on a selection

- **WHEN** the user selects `- Ideas` and the block under it with `Vj` and types `3\H`
- **THEN** both blocks start with `### `, in one undo step

### Requirement: Default keys meet no LazyVim key

With LazyVim's `mapleader`, Space, and LazyVim's `maplocalleader`, `\`, no key in the table of `Default keys in a Logseq graph buffer` SHALL equal a key that LazyVim or its `lang.markdown` extra maps in a Markdown buffer, start one, or extend one. The text objects `ir`, `ar`, `iO` and `aO` SHALL be the exception: they extend the `i` and `a` that LazyVim's mini.ai maps in operator-pending and visual mode, as every text object does. mini.ai defines no `r` or `O` text object, so these keys hide none of mini.ai's objects.

#### Scenario: The default keys

- **WHEN** LazyVim with the `lang.markdown` extra opens a Markdown file outside a Logseq graph
- **THEN** `mapcheck` returns nothing for each default key in normal mode, and in visual mode for each `<localleader>` key that also takes a selection: the task, priority, heading, reference and embed keys

#### Scenario: A new default lands on a LazyVim key

- **WHEN** a change makes `<leader>ca`, LazyVim's code action key, the default key of an action
- **THEN** `mise run nvim:lazyvim-check` fails and names the key

#### Scenario: The link text object beside mini.ai

- **WHEN** LazyVim opens a page of a Logseq graph holding `- See [[Fruit/Apple]] (soon)`, the user types `yir` with the cursor on `Fruit`, then `yi(` with the cursor on `soon`
- **THEN** `yir` copies `Fruit/Apple` and `yi(` copies `soon`

#### Scenario: The block text object beside mini.ai

- **WHEN** LazyVim opens a page of a Logseq graph holding `- Apple`, a child `- Pear` and `- Plum`, and the user types `daO` on `- Apple`
- **THEN** the page holds only `- Plum`

### Requirement: Display defaults in a Logseq graph buffer

In a buffer with the `logseq_gardener` client, the plugin SHALL turn on each of these when its option is `true`, the default, and turn it off in that buffer when its option is `false`, including where LazyVim would turn it on:

- `fold`: fold the buffer's windows with `vim.lsp.foldexpr()`. When Neovim reads the file again and LazyVim's `FileType` autocommand switches the windows to Tree-sitter's `foldexpr`, switch them back to `vim.lsp.foldexpr()`. Set `foldlevel` to 99 only the first time a window shows the buffer, so the folds the user opened or closed stay that way when they come back to the page. Close the fold of each block that has a `collapsed:: true` line whenever Neovim has the server's folds for the buffer's current text: when the client attaches, after Neovim reads the file again, and when a window shows the buffer for the first time. Logseq 0.10.15 does the same: it reads `collapsed:: true` each time it parses the file ([graph_parser/block.cljs#L587-L591](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L587-L591)) and hides the children of a collapsed block ([components/block.cljs#L1706-L1714](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1706-L1714)). Off, the windows fold with Tree-sitter's `foldexpr`.
- `inlay_hints`: enable inlay hints for the buffer; off, disable them for the buffer.
- `codelens`: enable code lenses for the buffer with `vim.lsp.codelens.enable` and answer the lens command `lsg.namespacePages` with the `:Lsg hierarchy` picker.
- `keep_format`: set `vim.b.autoformat` to `false` for the buffer, so LazyVim runs none of its Markdown formatters on save and the file keeps its tabs. Format on save with `lsg lsp` follows the `format` option instead.
- `highlight`: draw the server's `string` semantic tokens with the group `LsgHighlight`, defined with `default = true` as a background of `#fef3ac` and text of `#262626` and defined again after each `ColorScheme` event.

Each setting SHALL be local to the buffer or its windows.

#### Scenario: Fold a block

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults and the fold on `- Apple cake #[[multi word]] #sweet` is closed
- **THEN** the lines of that block's children are inside the closed fold and the line `- Pear tart` is not

#### Scenario: A page opens with its collapsed block folded

- **WHEN** LazyVim opens a page whose block `- Fruit` has a `collapsed:: true` line and children, and whose block `- Open` has a child and no `collapsed::` line
- **THEN** the children of `- Fruit` are inside a closed fold and the child of `- Open` is not

#### Scenario: A collapsed block folds again after another program changes the page

- **WHEN** LazyVim shows a page whose block `- Fruit` has a `collapsed:: true` line and children, another program saves the page, and `:checktime` reads it again with LazyVim's `FileType` autocommand setting Tree-sitter's `foldexpr`
- **THEN** the window folds with `vim.lsp.foldexpr()` and the children of `- Fruit` are inside a closed fold

#### Scenario: A fold the user opened stays open when the user comes back to the page

- **WHEN** LazyVim shows a page whose block `- Fruit` has a `collapsed:: true` line and children, the user opens the fold of `- Fruit` with Neovim's own `zo`, which leaves the line in the file, then opens another page in the same window and goes back to the first page
- **THEN** the fold of `- Fruit` is still open

#### Scenario: A block reference's text

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults
- **THEN** `vim.lsp.inlay_hint.get()` holds one hint on the line of `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with the label `Store apart from [[Fruit/Pear]].`

#### Scenario: Turn folding off

- **WHEN** `setup` runs with `fold = false` and the plugin opens `pages/Recipes.md`
- **THEN** the window's `foldexpr` is `v:lua.vim.treesitter.foldexpr()`

#### Scenario: Save a page in LazyVim

- **WHEN** LazyVim with the `lang.markdown` extra saves an unchanged Logseq page indented with tabs
- **THEN** the file is unchanged

### Requirement: Outline editing keys in a Logseq graph buffer

Unless the option `editing` is `false`, a `markdown` buffer in a Logseq graph SHALL:

- write `- ` at the start of each new line that Enter, `o` or `O` opens, through `comments` holding `b:-` and `formatoptions` holding `r` and `o`;
- indent each new line from Enter, `o` or `O` through `indentexpr`:
  - after a block whose children are in a closed fold, at the folded block's indent, as Logseq's Enter does on a collapsed block;
  - after a block whose children are showing, at its first child's indent, so the new block becomes the block's first child, as Logseq 0.10.15's Enter does on a block with children ([editor.cljs#L428-L453](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L428-L453));
  - anywhere else, at the indent of the line the cursor was on;
- open the new block after a block's last line, above its first child, when the person presses `o` on any line of the block or Enter at the end of its first line. The block keeps its properties and any other lines under its first line, as Logseq 0.10.15's Enter keeps a block's built-in properties on it ([editor.cljs#L298-L320](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L298-L320));
- repeat that `o` with `.` on another block, opening the new block after that block's last line with the same text, without a repeat plugin; a count on `.` replaces the count of `o`;
- open `count` new blocks after the block's last line for `o` with a count, one below the other at the first new block's level, and undo them with one `u`;
- split the block at the cursor on Enter inside a line, and add a line to the block on Enter at the end of a later line;
- indent with tabs, as Logseq writes blocks, through `noexpandtab` and `shiftwidth=0`;
- indent with `<Tab>` and outdent with `<S-Tab>` the cursor's block with its children in insert and normal mode, and the selected blocks in visual mode, as Logseq 0.10.15's Tab and Shift+Tab do on the block being edited and on a selected block ([editor.cljs#L2834-L2847](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2834-L2847)); while a snippet is active, insert-mode `<Tab>` jumps to the snippet's next field, and while sidekick.nvim shows an edit suggestion, normal-mode `<Tab>` jumps to or applies that suggestion;
- in normal mode, repeat `<Tab>` or `<S-Tab>` for a count, undo the moves with one `u`, and repeat them with `.` on another block, without a repeat plugin; a count on `.` replaces the count of the key;
- map normal-mode `<C-i>` to Neovim's jump forward, so `<C-i>` jumps forward in a terminal that sends `<C-i>` and `<Tab>` as different keys;
- leave `>>` and `<<` as Neovim's one-line shift;
- move the cursor's block with its children past the block before it with `<A-k>` and past the block after it with `<A-j>`, in normal, insert and visual mode, as Logseq's `mod+shift+up` and `mod+shift+down` do;
- leave Vim's insert-mode `<C-d>` and `<C-u>` as they are, so after Enter `<C-d>` outdents the new block and `<C-u>` deletes its `- `;
- wrap a block with `gq` at spaces outside links, block references, macros and inline code.

A line in a code fence or above the first block SHALL keep the key's LazyVim meaning. When blink.cmp is installed, its insert-mode `<Tab>` and `<CR>` SHALL fall back to the Logseq graph's `<Tab>` and `<CR>` when blink.cmp has nothing to do.

#### Scenario: A new block under a block with children

- **WHEN** the cursor is on a top-level block with one child, and the user presses `o` and types `New`
- **THEN** `- New` sits one tab deeper as the block's first child, and the old child sits below `- New` at the same depth

#### Scenario: A new block after a block without children

- **WHEN** the cursor is on a block with no children, and the user presses `o`
- **THEN** the new block is at the same level as that block

#### Scenario: A new block after a closed fold

- **WHEN** the cursor is on a top-level block whose children are in a closed fold, and the user presses `o`
- **THEN** the new block comes after the children, at the top level

#### Scenario: A new block after a block's properties

- **WHEN** the cursor is on a top-level block followed by the property line `id:: 1234` and a child, and the user presses `o` and types `New`
- **THEN** `- New` sits after the `id:: 1234` line, one tab deeper, as the block's first child, and `id:: 1234` stays on the block

#### Scenario: Repeat o on another block with properties

- **WHEN** the user presses `o` on `- Apple`, which has the property line `id:: 1`, types `Quince` and presses Escape, then moves to `- Plum`, which has the property line `id:: 2` and a child, and presses `.`
- **THEN** `- Quince` sits after the `id:: 2` line as the first child of `- Plum`, `id:: 2` stays on `- Plum`, and `u` removes only that new block

#### Scenario: o with a count on a block with properties

- **WHEN** the cursor is on a top-level block followed by the property line `id:: 1` and a child, and the user presses `2o`, types `Quince` and presses Escape
- **THEN** two `- Quince` blocks sit after the `id:: 1` line, each one tab deeper, and one `u` removes both

#### Scenario: Enter at the end of the first line of a block with properties

- **WHEN** the cursor is at the end of a block's first line, the block has the property line `id:: 1234` and no children, and the user presses Enter and types `New`
- **THEN** `- New` sits after the `id:: 1234` line, at the block's level

#### Scenario: Enter inside a block's first line

- **WHEN** the cursor is inside a block's first line, before its last character, and the user presses Enter
- **THEN** the text after the cursor starts a new block right below, as Logseq's Enter splits a block

#### Scenario: Indent a block with its children

- **WHEN** the cursor is in insert mode on a top-level block with one child, after a sibling block, and the user presses `<Tab>`
- **THEN** the block and its child are each one tab deeper, under the sibling

#### Scenario: Move a block with its children

- **WHEN** the cursor is on the second of two top-level blocks, which has a child, and the user presses `<A-k>`
- **THEN** that block and its child come before the first block

#### Scenario: A code fence

- **WHEN** the cursor is on a line inside a code fence and the user presses `<A-j>`
- **THEN** the line moves down one line, as LazyVim's `<A-j>` does

#### Scenario: Indent a block in normal mode

- **WHEN** the cursor is in normal mode on a top-level block with one child, after a sibling block, and the user presses `<Tab>`
- **THEN** the block and its child are each one tab deeper, under the sibling, and the cursor stays on the same text
- **AND** `u` puts both lines back

#### Scenario: Repeat a normal-mode indent on another block

- **WHEN** the user presses `<Tab>` in normal mode on a block, moves to the next top-level block and presses `.`
- **THEN** that block also moves one tab deeper, under the block above it

#### Scenario: Outdent a block two levels

- **WHEN** the cursor is in normal mode on a block three tabs deep, the last child of its parent and of its grandparent, and the user presses `2<S-Tab>`
- **THEN** the block is one tab deep, and one `u` puts it back three tabs deep

#### Scenario: Tab on the page's properties

- **WHEN** the cursor is in normal mode on a page property above the first block, the jumplist has a newer position, and the user presses `<Tab>`
- **THEN** the cursor jumps to the newer position and the buffer is unchanged

### Requirement: Tab and Shift+Tab move blocks through the server

In a Logseq graph buffer with `editing` on, `<Tab>` and `<S-Tab>` in insert, normal and visual mode SHALL run `lsg.indentBlocks` in the buffer's `logseq_gardener` client, with `position` at the cursor's line, or `range` over the selected lines in visual mode, `indent` true for `<Tab>`, and `options` from `shiftwidth()` and `expandtab`. They SHALL wait for the answer, replace the answer's lines in the buffer, and keep the cursor on the same text, as the outline keys requirement describes. On a line above the first block or in a code fence, and when the answer is `null`, the key SHALL keep its LazyVim meaning. They SHALL wait up to a second for the buffer's client to attach. When no `logseq_gardener` client is attached by then, when the client does not offer `lsg.indentBlocks`, or when no answer comes within a second, the key SHALL leave the buffer unchanged and say why with `vim.notify`.

#### Scenario: Tab asks the server

- **WHEN** the cursor is in insert mode on `- Pear` in a page that reads `- Apple`, `- Pear`, `\t- Asian`, and the user presses `<Tab>`
- **THEN** Neovim runs `lsg.indentBlocks`, and the buffer reads `- Apple`, `\t- Pear`, `\t\t- Asian`

#### Scenario: Logical outdenting comes from the server

- **WHEN** the garden sets `:editor/logical-outdenting? true` and the user presses `<S-Tab>` in normal mode on `\t- Kiwi` in a page that reads `- Apple`, `\t- Kiwi`, `\t- Pear`
- **THEN** the buffer reads `- Apple`, `\t- Pear`, `- Kiwi`, and the cursor is on `- Kiwi`

#### Scenario: No server to ask

- **WHEN** no `logseq_gardener` client is attached to the buffer and the user presses `<Tab>` in normal mode on a block
- **THEN** the buffer is unchanged and a notice says that `lsg lsp` is not attached

### Requirement: Turn off blink.cmp's Path source in a Logseq graph buffer

`lazy.lua` SHALL hold an optional spec for `saghen/blink.cmp` whose Path source is disabled in a buffer whose `logseq_gardener` client lists `/` among its completion trigger characters, unless the option `hide_path_source` is `false`.

#### Scenario: Complete an asset link

- **WHEN** blink.cmp is installed and the user types `](../assets/` in a Logseq page
- **THEN** the completion menu holds the server's items and no item from the Path source

### Requirement: Keep Marksman and markdownlint out of a Logseq graph's buffers

Unless the option `exclude_markdown_tools` is `false`, a `markdown` buffer in a Logseq graph SHALL get no Marksman client and no diagnostics from LazyVim's `markdownlint-cli2` linter. `setup` SHALL set the `root_dir` of the server `marksman` with `vim.lsp.config`, to a function that calls `on_dir` only for a buffer outside a Logseq graph, with the root found from Marksman's `root_markers`. `lazy.lua` SHALL hold an optional spec for `mfussenegger/nvim-lint` that sets LazyVim's `condition` for the linter `markdownlint-cli2` to false for a file in a Logseq graph. A Markdown buffer outside a Logseq graph SHALL keep both tools as LazyVim sets them.

#### Scenario: A page of a Logseq graph in LazyVim

- **WHEN** LazyVim with the `lang.markdown` extra opens `pages/Recipes.md` in the fixture Logseq graph
- **THEN** a `logseq_gardener` client is attached to the buffer and no `marksman` client is
- **AND** the buffer has no diagnostic whose source is `markdownlint`

#### Scenario: A Logseq graph in a subfolder of a repository

- **WHEN** LazyVim opens a page of a Logseq graph whose folder sits inside a git repository
- **THEN** no `marksman` process starts for that buffer

#### Scenario: A Markdown file beside a Logseq graph

- **WHEN** LazyVim opens a Markdown file in a git repository, with no `logseq/config.edn` at or above the file
- **THEN** a `marksman` client attaches with the repository's root as its root
- **AND** the `markdownlint-cli2` linter runs for the buffer

#### Scenario: Turn the option off

- **WHEN** `setup` runs with `exclude_markdown_tools = false` and LazyVim opens a page of a Logseq graph
- **THEN** a `marksman` client attaches to the buffer beside `logseq_gardener`

#### Scenario: A config without Marksman or nvim-lint

- **WHEN** a config with neither nvim-lspconfig nor nvim-lint calls `require("lsg").setup()` and opens a page of a Logseq graph
- **THEN** Neovim reports no error and the buffer's only client is `logseq_gardener`

### Requirement: Tell another config which Logseq graph a buffer is in

`require("lsg").garden_root(bufnr)` SHALL return the folder at or above the buffer that holds `logseq/config.edn`, or nil when there is none. It SHALL use the test that decides where `lsg lsp` starts.

#### Scenario: A buffer in a Logseq graph

- **WHEN** a config calls `require("lsg").garden_root(bufnr)` for the buffer of `pages/Recipes.md` in the fixture Logseq graph
- **THEN** the call returns the fixture Logseq graph's folder

#### Scenario: A buffer outside a Logseq graph

- **WHEN** a config calls `require("lsg").garden_root(bufnr)` for a Markdown file with no `logseq/config.edn` at or above it
- **THEN** the call returns nil

#### Scenario: A config with its own Marksman root

- **WHEN** a config sets its own `root_dir` for `marksman`, and that function returns without calling `on_dir` when `garden_root` returns a folder
- **THEN** no `marksman` client attaches to a page of a Logseq graph

### Requirement: Health check

`:checkhealth lsg` SHALL report the `lsg` the plugin runs: where it came from (the `cmd` option, the plugin's own build, the release download, or `PATH`), its path, the version `lsg --version` prints, and the plugin's version, read from `version` in the plugin's `Cargo.toml`. It SHALL warn when the two versions differ, and report an error when no `lsg` can run. It SHALL say when a download is running or failed, with the reason, and when the platform has no prebuilt `lsg`. It SHALL say, as information, when the `lsg` on `PATH` is a different version from the one the plugin runs. It SHALL also report whether Neovim is 0.12 or newer, whether the current buffer is in a Logseq graph, and whether a `logseq_gardener` client is attached to it. It SHALL warn when `vim.g.maplocalleader` equals `vim.g.mapleader`, saying that the plugin's `<localleader>` keys then share their first key with the `<leader>` menus, and naming the `keys` option. It SHALL warn when a `marksman` client is attached to a Logseq graph buffer while `exclude_markdown_tools` is on. It SHALL report, as information, whether the current buffer's `logseq_gardener` client is served by a shared server, and for a shared server its process id and the number of editors it serves, read from `lsg/status`. It SHALL list the main-loop stalls the plugin recorded in the running session, newest first, each with its time, length, mode and memory, and the path of `lsg-stalls.log`, as a warning; with none, it SHALL say so as information.

#### Scenario: Matching versions

- **WHEN** the `lsg` the plugin runs prints the version in the plugin's `Cargo.toml` and `:checkhealth lsg` runs in a page of a Logseq graph
- **THEN** every item reports OK, and the `lsg` item names where that `lsg` came from

#### Scenario: A different lsg

- **WHEN** the plugin's `Cargo.toml` says `0.0.130`, the config sets `cmd = { "lsg", "lsp" }`, and `lsg --version` prints `0.0.128`
- **THEN** `:checkhealth lsg` warns that `lsg` 0.0.128 differs from the plugin's 0.0.130, and advises removing `cmd` so the plugin runs the `lsg` of its release

#### Scenario: No lsg can run

- **WHEN** the platform has no prebuilt `lsg` and `lsg` is not on `PATH`
- **THEN** `:checkhealth lsg` reports an error that names `mise use -g github:codekiln/logseq-gardener` as one way to install it

#### Scenario: mise installed a newer lsg

- **WHEN** the plugin runs its downloaded `lsg` 0.0.210 and the `lsg` on `PATH` is 0.0.211
- **THEN** `:checkhealth lsg` reports OK for 0.0.210 and says, as information, that the `lsg` on `PATH` is 0.0.211 and that the plugin runs the `lsg` of its own release

#### Scenario: The local leader equals the leader

- **WHEN** a config sets `vim.g.maplocalleader = " "` in LazyVim and `:checkhealth lsg` runs
- **THEN** the report warns that the plugin's keys share Space with the `<leader>` menus
- **AND** its advice gives the line `vim.g.maplocalleader = "\\"`, the file `lua/config/options.lua`, and a `keys` option entry that moves a single key

#### Scenario: LazyVim's leader keys

- **WHEN** `:checkhealth lsg` runs in LazyVim with its default leader keys
- **THEN** the report holds no warning about the local leader

#### Scenario: Another config replaced Marksman's root

- **WHEN** a config sets its own `root_dir` for `marksman` that starts it in a Logseq graph, and `:checkhealth lsg` runs in a page of a Logseq graph
- **THEN** the report warns that Marksman is attached to the buffer
- **AND** its advice gives a `root_dir` function that calls `require("lsg").garden_root`, ready to paste, and names `:lsp stop marksman` to stop Marksman in the running session

#### Scenario: Stalls while typing

- **WHEN** Neovim's main loop stopped for 1.4 s while a person typed in a page, and `:checkhealth lsg` runs
- **THEN** the report warns with that stall's time, its length of 1.4 s, the mode `i`, Neovim's memory, and the path of `lsg-stalls.log`

#### Scenario: No stalls

- **WHEN** no stall was recorded in the running session and `:checkhealth lsg` runs
- **THEN** the report says, as information, that Neovim's main loop has not stopped for a second or more while typing in a Logseq page

#### Scenario: Two Neovims share the server

- **WHEN** two Neovims have pages of the fixture garden open and `:checkhealth lsg` runs in one of them
- **THEN** the report says, as information, that the garden's server is shared by 2 editors, with the server's process id

### Requirement: Record main-loop stalls while typing

While a person is in insert mode in a buffer that a `logseq_gardener` client is attached to, including a command run from insert mode with `<C-o>` and a Press ENTER prompt reached from it, the plugin SHALL notice when Neovim's main loop stops for one second or more, and SHALL write one line to `lsg-stalls.log` in `stdpath("log")` for that stall, with the local time, the stall's length in milliseconds, the mode `nvim_get_mode` gave when the loop ran again, whether Neovim was blocked waiting for input, Neovim's resident memory in MB, and the buffer's file name. It SHALL keep the session's stalls in memory for `:checkhealth lsg`. The first stall of two seconds or more in a session SHALL show one warning with `vim.notify` that gives the stall's length, mode and memory and names `:checkhealth lsg`. The watch SHALL stop when Neovim enters any other mode, so Neovim does no extra work while idle. The `stall_log` option, `true` by default, SHALL turn the watch off when `false`.

A stall that the record helps explain is the one in [Issue #1638](https://github.com/codekiln/logseq-gardener/issues/1638), where typed letters never appeared: a mode of `r` or memory in the hundreds of MB points to a held Press ENTER prompt, and a mode of `i` with normal memory points to work done on the main loop.

#### Scenario: A stall while typing

- **WHEN** a person types in a page and Neovim's main loop is busy for 1.3 s
- **THEN** `lsg-stalls.log` gains a line with a length of at least 1000 ms, the mode `i` and Neovim's memory
- **AND** no warning shows, because the stall is shorter than two seconds

#### Scenario: A long stall

- **WHEN** a person types in a page and Neovim's main loop is busy for 2.5 s, for the first time in the session
- **THEN** `lsg-stalls.log` gains a line for it, and one warning names the stall's length, the mode and `:checkhealth lsg`
- **AND** a second long stall in the same session adds a line and shows no warning

#### Scenario: Short pauses

- **WHEN** a person types in a page and the main loop's longest pause is 300 ms
- **THEN** `lsg-stalls.log` gains no line

#### Scenario: Outside insert mode or outside a graph

- **WHEN** Neovim is in normal mode, or in insert mode in a Markdown file outside a Logseq graph
- **THEN** the plugin runs no timer and records no stall

#### Scenario: A command run from insert mode

- **WHEN** a person in insert mode in a page presses `<C-o>`, runs a command that holds the main loop for 2.5 s, and is back in insert mode
- **THEN** `lsg-stalls.log` gains a line for the stall, and the watch keeps running after the command

#### Scenario: Turned off

- **WHEN** a config sets `stall_log = false` and a person types in a page while the main loop is busy for 1.3 s
- **THEN** the plugin runs no timer, and `lsg-stalls.log` gains no line

### Requirement: Release the plugin with lsg

Each release tag `vX.Y.Z` SHALL carry the plugin, and `Cargo.toml` at that tag SHALL hold `version = "X.Y.Z"`. A commit that changes only the plugin's files SHALL lead to a release pull request like a commit that changes the Rust code, and `mise run release:impact-test` SHALL check that case.

#### Scenario: A release

- **WHEN** release-plz tags `v0.0.130`
- **THEN** `lua/lsg/` and `plugin/lsg.lua` are in the tag, and `Cargo.toml` at that tag holds `version = "0.0.130"`

#### Scenario: A plugin-only fix

- **WHEN** a `🩹 fix` commit that changes only `lua/lsg/keys.lua` merges into `main`
- **THEN** release-plz opens a release pull request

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

### Requirement: Check in LazyVim that a search for todo finds `\t` and that `/todo` and `/t` write `TODO`

In a Logseq page, `mise run nvim:lazyvim-check` SHALL check that LazyVim's keymap picker, which `<leader>sk` opens, lists the buffer's `\t` key for the search `todo` and for the search `task`. It SHALL also type `/todo`, and then `/t`, one character at a time on the empty bullet of a new page, and check each time that blink.cmp's menu lists `TODO` first and that accepting `TODO` leaves the line `- TODO `.

#### Scenario: Search the keymap picker for todo

- **WHEN** the check opens LazyVim's keymap picker in `pages/Recipes.md` with the search `todo`
- **THEN** the picker lists `\t`

#### Scenario: Search the keymap picker for task

- **WHEN** the check opens LazyVim's keymap picker in `pages/Recipes.md` with the search `task`
- **THEN** the picker lists `\t`

#### Scenario: Complete /todo on a new page

- **WHEN** the check types `/todo` after the bullet of a new page and accepts the first item
- **THEN** the first item was `TODO` and the line reads `- TODO `

#### Scenario: Complete /t on a new page

- **WHEN** the check types `/t` after the bullet of a new page and accepts the first item
- **THEN** the first item was `TODO` and the line reads `- TODO `

### Requirement: Neovim checks or unchecks a task

`\d`, for done, and `:Lsg done` SHALL run `lsg.toggleTaskDone` on the block under the cursor, or on the lines of a visual selection, so one key does what a click on Logseq's checkbox does. The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg done` and its key, and say which markers it writes and when the server changes nothing. `mise run lsp:nvim-check` SHALL run `:Lsg done` on `- TODO Ideas` in the fixture garden and fail unless the line reads `- DONE Ideas`, and a second run writes `- LATER Ideas`, the fixture garden's first marker.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports that `:Lsg done` wrote `- DONE Ideas` and then `- LATER Ideas`, and the task exits with status 0

#### Scenario: Finish the tasks of a selection

- **WHEN** the user selects three `TODO` blocks with `V2j` and types `\d`
- **THEN** each of the three blocks reads `DONE`

### Requirement: Fold keys write the fold to the page

With `fold` on, in a buffer with the `logseq_gardener` client, the plugin SHALL map `zc`, `zo`, `za`, `zC`, `zO`, `zA`, `zM` and `zR` in normal mode for that buffer. Each key SHALL run Neovim's own command with its count. After Neovim's command runs, for each block with children whose own fold is visible in the current window, the plugin SHALL write `collapsed:: true` when that fold is closed and remove the block's `collapsed::` line when it is open. A block inside its parent's closed fold, and a block with no fold yet, SHALL keep its line as it is. Each key SHALL have its own description, which is what the key does followed by `(writes collapsed::)`: `zc` is `Close fold`, `zo` is `Open fold`, `za` is `Toggle fold`, `zC` is `Close folds recursively`, `zO` is `Open folds recursively`, `zA` is `Toggle folds recursively`, `zM` is `Close all folds` and `zR` is `Open all folds`.

The plugin SHALL write the line after the block's first line and the property lines that follow it, indented by the block's indentation plus two spaces, where Logseq 0.10.15 writes it. A block without children SHALL get no line. The edit SHALL be an ordinary buffer edit with its own undo step. Before it runs a key, the plugin SHALL wait up to one second for the server's folding answer to the buffer's current version, so a key pressed right after an edit acts on folds that match the text.

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL say which keys write the fold, where the line goes, and that a click in the fold column writes nothing. `mise run lsp:nvim-check` SHALL check each scenario below.

#### Scenario: Each fold key says what it does

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults
- **THEN** `zA` is described as `Toggle folds recursively (writes collapsed::)`, and no two fold keys share a description

#### Scenario: Close a block with children

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults and `zc` runs on the line `- Apple cake #[[multi word]] #sweet`
- **THEN** a line of two spaces and `collapsed:: true` follows the line `serves:: 8`, and the fold at `- Apple cake` is still closed after the server's next folding answer

#### Scenario: Undo and open

- **WHEN** `u` runs after that `zc`, and later `zc` and `zo` run on the same block
- **THEN** the page holds no `collapsed::` line after each step

#### Scenario: Close a nested block

- **WHEN** `zc` runs on the nested block `- Peel four [[Malus]] from the cellar.`, indented by one tab
- **THEN** a line of a tab, two spaces and `collapsed:: true` follows that line

#### Scenario: Close and open every block

- **WHEN** `zM` runs with the nested block already closed, and then `zR` runs
- **THEN** after `zM` each top-level block with children has the line and the nested block keeps its own, and after `zR` the page holds no `collapsed::` line

#### Scenario: A block without children

- **WHEN** `zc` runs on a block that has a property line and no children
- **THEN** the page is unchanged

### Requirement: A new page or journal opens with one empty bullet

Unless the option `editing` is `false`, a buffer of a Logseq graph's `pages/` folder whose file does not exist and whose buffer is empty SHALL be given one line, `-`, and no file written. `:Lsg journal` SHALL do the same for a journal of a day that has no file and for which the server wrote no template.

#### Scenario: Today's journal has no file

- **WHEN** the user presses `\jj` in a graph whose `logseq/config.edn` names no journal template and today's journal has no file
- **THEN** the buffer holds `-` and no file is on disk

#### Scenario: A link to a page with no file

- **WHEN** the user presses `gd` on `[[Weekend Plan]]` and the graph has no page of that name
- **THEN** the buffer at `pages/Weekend Plan.md` holds `-` and no file is on disk

#### Scenario: A journal template

- **WHEN** the graph's `logseq/config.edn` names a journal template and the user opens today's journal
- **THEN** the buffer holds the template's blocks and no extra `-`

#### Scenario: A file with text

- **WHEN** the user opens a page whose file holds text
- **THEN** the buffer holds that text unchanged

### Requirement: The first text typed on an empty bullet follows a space

Unless the option `editing` is `false`, the first character typed at the end of a line of a Logseq graph buffer that holds only an optional indent and `-` SHALL be inserted after one space.

#### Scenario: Start the first block

- **WHEN** the buffer holds `-` and the user presses `A` and types `Capture a thought`
- **THEN** the line is `- Capture a thought`

#### Scenario: A line with text

- **WHEN** the user presses `A` on the line `- Plan` and types the word `more` after a space
- **THEN** the line is `- Plan more`

### Requirement: A property typed on a page's first block becomes a page property

Unless the option `editing` is `false`, when a line of a Logseq graph buffer that has only blank lines above it reads `- `, then a key with no space or colon, then `:: `, the plugin SHALL delete the line's `- `, as soon as the person types the space after `::` or, when the keys came from a macro or `.`, when Insert mode ends. Logseq 0.10.15 writes a page's first block without its dash when the block's first line holds `:: `, and reads the lines before the first `-` as the page's properties ([`file/core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L34-L46)). `u` SHALL undo the whole insert, the dash included.

#### Scenario: Tag a page above its first block

- **WHEN** the buffer holds `- Ada wrote the first program.` and the user presses `gg`, `O`, types `tags:: [[Person]]` and presses `Esc`
- **THEN** the buffer holds `tags:: [[Person]]` and then `- Ada wrote the first program.`

#### Scenario: A property typed on a new page's empty bullet

- **WHEN** the buffer holds `-` and the user presses `A`, types `alias:: Countess` and presses `Esc`
- **THEN** the buffer holds `alias:: Countess`

#### Scenario: A block that is not the page's first

- **WHEN** the buffer holds `- Ada` and `- Babbage` and the user presses `G`, `O` and types `type:: person`
- **THEN** the new line reads `- type:: person`

#### Scenario: `::` later in a block's text

- **WHEN** the buffer holds `- Ada` and the user presses `gg`, `O` and types `write tags:: here`
- **THEN** the new line reads `- write tags:: here`

### Requirement: Turn off blink.cmp's Snippets source in a Logseq graph buffer

`lazy.lua` SHALL hold an optional spec for `saghen/blink.cmp` whose Snippets source is disabled in a Markdown buffer of a Logseq graph, and stays on in a buffer of another type under the graph, unless the option `hide_snippets_source` is `false`. The server's own items, including its snippet-format items, SHALL stay.

#### Scenario: Type a word that fuzzy-matches a snippet

- **WHEN** blink.cmp is installed and the user types `- Capture a thought` in a Logseq page
- **THEN** the completion menu offers no item from the Snippets source
- **AND** Enter at the end of the line starts a new block

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** the user types in a Markdown file with no `logseq/config.edn` at or above it
- **THEN** the Snippets source is on as LazyVim sets it

### Requirement: Turn off blink.cmp's word sources in a Logseq graph buffer

In a Markdown buffer of a Logseq graph, `lazy.lua`'s optional spec for `saghen/blink.cmp` SHALL disable each configured source that lists plain words: blink.cmp's Buffer source, and the sources whose module is `blink-ripgrep`, `blink-cmp-dictionary`, `blink-cmp-words` or `blink-cmp-spell`. Each source SHALL keep its own `enabled` setting everywhere else: in a buffer of another type under the graph, in a buffer with no file, and outside a Logseq graph. With `hide_word_sources = false`, the plugin SHALL leave every source's `enabled` setting unchanged. Logseq 0.10.15 opens a completion menu only after `/`, `<`, `::`, `#`, `[[` or `((`, and never for a plain word ([editor.cljs#L1875-L1935](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1875-L1935), [editor.cljs#L1605-L1610](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1605-L1610)).

lsg's language server chooses which page names blink.cmp's completion menu lists, and the requirements in `openspec/specs/language-server/spec.md` cover each kind of page Logseq shows, from aliases to journals with no file. The plugin decides only which blink.cmp sources run in a buffer, so these scenarios vary the buffer: a journal beside another Markdown file, a journal opened with `\jj`, and a Markdown file outside a graph.

#### Scenario: Enter after `thought` with a Markdown file open beside the journal

- **WHEN** blink.cmp is installed, a Markdown file that holds `thought` and `thoughts` is open in a split beside today's journal, and the user types `- Capture a thought` in the journal
- **THEN** the completion menu offers no item from the Buffer source
- **AND** Enter at the end of the line starts a new block

#### Scenario: Page names after `[[` in a journal that `\jj` opened

- **WHEN** the user opens today's journal with `\jj` and types `[[Rec`
- **THEN** the completion menu lists `Recipes`
- **AND** every item in the menu comes from the language server

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** the user types in a Markdown file with no `logseq/config.edn` at or above it
- **THEN** the Buffer source is on as LazyVim sets it

### Requirement: Complete page names in blink.cmp's command line

`lazy.lua`'s optional spec for `saghen/blink.cmp` SHALL override the completion request of blink.cmp's command-line source. The plugin SHALL answer that request itself on a command line that holds `:Lsg page`, a space and a name. On that line, when the current buffer's `logseq_gardener` client offers `lsg.pageNames`, the plugin SHALL ask `lsg.pageNames` for the whole name typed before the cursor, list each name the server returns in the server's order, replace the whole typed name with the chosen one, and mark the list incomplete so blink.cmp asks again on the next keystroke. Any other command line, or a buffer without such a client, SHALL get blink.cmp's own completion.

lsg's language server chooses which page names it returns for `lsg.pageNames`, and in what order, following Logseq 0.10.15's page search. The requirements in `openspec/specs/language-server/spec.md` cover each kind of page Logseq shows, such as aliases, journals and pages that only a link names. The plugin changes only how blink.cmp asks for those names and shows them, so the cases here are the ones the editor affects: a namespace with more names than the server returns, a name with a space, and a name typed in another letter case.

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

### Requirement: Check block references in LazyVim's completion menu

`mise run nvim:lazyvim-check` SHALL also write a small Logseq graph, open its journal in LazyVim, type `- See ((` and a block's words one key at a time, and read the menu that blink.cmp shows. It SHALL do this for a block of the open journal that has no id and shares its first words with other blocks, a block of another page with the same first words, a block with an id, and a block whose words hold punctuation.

The check SHALL pass for a block when the menu shows the block within its first three words, typing more words or pressing `<C-n>` selects it, `<CR>` writes `((id))` with the block's own id when it has one and leaves the cursor after the reference, the block's buffer or file holds that `id::`, `gd` on the reference moves to the block, and `<C-o>` returns to the reference. Otherwise the check SHALL fail and name the block.

The check SHALL also type `- See ((Today the Neovim`, press `<C-n>` three times, then `<Esc>`, and fail when the line holds a reference whose id no block holds after any of those keys.

The check SHALL change no LazyVim key and no blink.cmp option. It SHALL report, without failing, whether the menu draws one line for two blocks that differ only past the label's width, and whether the menu stays open through three `<C-n>` presses.

#### Scenario: A long block in the journal being typed into

- **WHEN** a person types `- See ((Today the Neovim guide` in a journal whose blocks begin `Today the Neovim`
- **THEN** the menu shows the block, which has no id yet; accepting it writes `((id))` in the line with the cursor after it, and an `id::` line with the same id under the block in the journal; and `gd` and `<C-o>` go to the block and back

#### Scenario: The server stops offering a block of the open buffer

- **WHEN** a change makes `lsg lsp` leave out a block of the buffer being typed into
- **THEN** `mise run nvim:lazyvim-check` fails and names the block

#### Scenario: Moving down the menu writes no id that no block holds

- **WHEN** a person types `- See ((Today the Neovim`, presses `<C-n>` three times and then `<Esc>` without accepting
- **THEN** after each key the line holds the typed text, or a reference to a block that has the id, and never a reference to an id no block holds

### Requirement: Act on the Logseq link under the cursor

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL find the link under the cursor by asking the server for `textDocument/documentHighlight` and taking the shortest range it returns that holds the cursor. A link SHALL be any place the server highlights for the cursor: a page reference `[[Page]]` or `[label]([[Page]])`, a tag `#tag` or `#[[Page]]`, a block reference `((id))` or a block's own `id::` value, a page that a property value names, a property key, which names the page Logseq makes for that key, or the date of a `SCHEDULED:` or `DEADLINE:` line, which names that day's journal; inside `{{embed ((id))}}` or `{{embed [[Page]]}}`, and inside the parentheses of `[label]([[Page]])` or `[label](((id)))`, the link SHALL be the reference inside. The plugin SHALL tell a block's own `id::` value by the highlight's kind, Write, which the server gives a declaration. The plugin SHALL offer, with the default keys:

- the text objects `ar` and `ir`, so `yar`, `var`, `cir` and every other operator work on a link. `ar` SHALL select the whole link. `ir` SHALL select the page name inside `[[` and `]]` or after `#`, and the id inside `((` and `))`. On a link written without brackets or `#`, such as a block's own `id::` value, a property key or a planning date, `ir` SHALL select the same text as `ar`. When the cursor is on no link, the text object SHALL select nothing, end the operator, and say that no Logseq link is under the cursor;
- `<localleader>yl`, which copies the link as a reference to paste elsewhere, to the unnamed register and the clipboard: `((id))` for a block reference or a block's own `id::` value, and `[[Page]]` for a page however the buffer names it, as `#tag` copies `[[tag]]` and a property key `due_date` copies `[[due-date]]`, the page Logseq makes for the key. On the date of a `SCHEDULED:` or `DEADLINE:` line, which has no reference to paste, `<localleader>yl` SHALL say that no Logseq link is under the cursor;
- `<localleader>l`, which shows a menu of what can be done with the link, each entry with the key that does it directly: open it, list its references, show its hover with the page's hierarchy, rename the page, copy its reference, and each code action the server offers on it, such as `Create the page Fruit/Quince` for a page with no file. Each entry SHALL run a request the server already answers. When LazyVim is loaded, the menu SHALL show LazyVim's keys for the LSP requests, `gd`, `gr`, `K`, `<leader>cr` and `<leader>ca`; otherwise it SHALL show Neovim's default LSP keys from `:help lsp-defaults`, `CTRL-]`, `grr`, `K`, `grn` and `gra`. The copy entry SHALL show the key set for `copy_link`, with a leading `<localleader>` written as `maplocalleader`, or `\` when it is unset, and no key when `copy_link` is `false`. On a block reference or a block's own `id::` value, the menu SHALL open the block and offer no rename.

Logseq has no text object or key for the link under the cursor, so these keys have no Logseq behavior to match. The keys act on the page or block that the server already finds for go to definition, so they add no page to what lsg knows, offers, shows or publishes.

#### Scenario: Copy the name and the whole link

- **WHEN** the cursor is on `Malus` in `[[Malus]]` and the user types `yir`, then `yar`
- **THEN** `yir` copies `Malus` and `yar` copies `[[Malus]]`

#### Scenario: A tag and a tag with spaces

- **WHEN** the cursor is on `#sweet` or on `#[[multi word]]` and the user types `yir`
- **THEN** `yir` copies `sweet` or `multi word`

#### Scenario: Copy a tag as a page reference

- **WHEN** the cursor is on `#sweet` and the user presses `<localleader>yl`
- **THEN** the unnamed register and the clipboard hold `[[sweet]]`

#### Scenario: A block reference inside an embed

- **WHEN** the cursor is on the id in `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}` and the user presses `<localleader>yl`
- **THEN** the unnamed register holds `((66f1a2b0-0000-4000-8000-000000000002))`

#### Scenario: A labelled link

- **WHEN** the cursor is on `Fruit/Pear` in `[the pear page]([[Fruit/Pear]])` and the user types `yir`, then presses `<localleader>yl`
- **THEN** `yir` copies `Fruit/Pear` and the unnamed register then holds `[[Fruit/Pear]]`

#### Scenario: A block's own id

- **WHEN** the cursor is on the value of `id:: 66f1a2b0-0000-4000-8000-000000000005` and the user presses `<localleader>yl`, then `<localleader>l`
- **THEN** the unnamed register holds `((66f1a2b0-0000-4000-8000-000000000005))`, and the menu offers to open the block and offers no rename

#### Scenario: A planning date

- **WHEN** the cursor is on `<2026-01-03 Sat>` in `SCHEDULED: <2026-01-03 Sat>` and the user presses `<localleader>yl`
- **THEN** the unnamed register is unchanged and lsg says that no Logseq link is under the cursor

#### Scenario: Plain text

- **WHEN** the cursor is on plain text and the user types `dar`
- **THEN** the buffer is unchanged and lsg says that no Logseq link is under the cursor

#### Scenario: The menu on a page with no file

- **WHEN** the cursor is on `[[Fruit/Quince]]`, which names a page with no file, in Neovim without LazyVim, and the user presses `<localleader>l`
- **THEN** the menu lists opening the page with `CTRL-]`, its references with `grr`, its hover with `K`, renaming it with `grn`, copying its reference with `\yl`, and `Create the page Fruit/Quince` with `gra`

#### Scenario: The menu shows the copy key that is set

- **WHEN** `setup` runs with `keys = { copy_link = "gy" }` and the user presses `<localleader>l` on `[[Fruit/Quince]]`
- **THEN** the menu lists copying its reference with `gy`; with `copy_link = false` the entry shows no key

#### Scenario: The menu in LazyVim

- **WHEN** the cursor is on `[[Fruit/Apple]]` in LazyVim and the user presses `<localleader>l`
- **THEN** the menu lists opening the page with `gd`, its references with `gr` and renaming it with `<leader>cr`

#### Scenario: Copy a property key written with `_`

- **WHEN** the cursor is on `due_date` in `due_date:: [[Fruit/Apple]]` and the user presses `<localleader>yl`
- **THEN** the unnamed register holds `[[due-date]]`, the page that go to definition opens

### Requirement: Select the Logseq block under the cursor

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL set the text objects `aO` and `iO` in operator-pending and visual mode, so `d`, `y`, `c`, `v` and every other operator act on a block. Both SHALL select whole lines. `aO` SHALL select the block under the cursor with its children: from the block's first line to the line before the next block at the same or a lower level, leaving out blank lines at the end. With a count, `aO` SHALL add each following block at the same level, up to the count, and stop at the end of the parent. `iO` SHALL select the block alone: its first line and the lines below it down to the line before its first child. A `- ` line inside a code fence SHALL start no block. When the cursor is above the first block, the text object SHALL select nothing, end the operator and say that no Logseq block is under the cursor. When `d` deletes with `iO` a block that has children, the plugin SHALL then remove one level of indent from each line of the children, in the same undo step, so the first child takes the deleted block's level.

Logseq 0.10.15 selects whole blocks with `Esc`, `shift+up` and `shift+down`, and its copy and cut take each selected block with its children ([shortcuts](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L295-L308), [copy](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1001-L1014), [cut](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1079-L1095)). `aO` matches that; `iO` is a LazyVim addition. The text object reads only the buffer's lines and decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Copy a block with its children

- **WHEN** a page holds `- Fruit`, its child `- Apple` with an `id::` line and the children `- Cox` and `- Gala`, and the user types `yaO` on the `id::` line
- **THEN** the unnamed register holds the lines from `- Apple` to `- Gala`, linewise

#### Scenario: Copy a block alone

- **WHEN** the user types `yiO` on `- Apple`
- **THEN** the unnamed register holds `- Apple` and its `id::` line

#### Scenario: Delete several sibling blocks

- **WHEN** `- Fruit` has the children `- Apple`, with its own children, and `- Pear`, and the user types `3daO` on `- Apple`
- **THEN** `- Apple`, its children and `- Pear` are deleted, and `- Fruit` and the block after it stay

#### Scenario: Delete a block and keep its children

- **WHEN** the user types `diO` on `- Apple`, whose children are `- Cox` and `- Gala` one level below it
- **THEN** `- Cox` and `- Gala` sit at the level `- Apple` had, and one `u` brings back `- Apple` and their indent

#### Scenario: No block under the cursor

- **WHEN** the user types `daO` on a page property line above the first block
- **THEN** no line is deleted and Neovim says `No Logseq block under the cursor`

### Requirement: Paste the clipboard's image into the page

`:Lsg image` SHALL paste the image on the system clipboard into the current Logseq graph buffer as Logseq 0.10.15 pastes one. It SHALL run `lsg.assetLink` with the buffer's URI and the file name `image.png`, save the clipboard's PNG image to the answer's `uri`, creating the `assets/` folder when it is missing, and then put the answer's `link` after the cursor, as `p` puts text, leaving the cursor on the link's last character. The text change SHALL be one undo step.

The plugin SHALL read the clipboard with the first tool that applies, as img-clip.nvim does ([clipboard.lua at 99848da](https://github.com/HakonHarnes/img-clip.nvim/blob/99848daf80/lua/img-clip/clipboard.lua)): `wl-paste --type image/png` when `WAYLAND_DISPLAY` is set, `xclip -selection clipboard -t image/png -o` when `DISPLAY` is set, `pngpaste -` on macOS, and `powershell.exe` on Windows. Before it asks the server, it SHALL check that the clipboard holds an image: `wl-paste --list-types` or `xclip -selection clipboard -t TARGETS -o` lists `image/png`, or `pngpaste -` or PowerShell's `Clipboard::GetImage()` succeeds.

When no tool applies, the plugin SHALL warn with the tools it looks for and change nothing. When the clipboard holds no image, it SHALL warn that the clipboard holds no image and change nothing. When saving fails, it SHALL warn with the tool's error, remove any partial file and leave the buffer unchanged.

#### Scenario: Paste a screenshot into a journal

- **WHEN** a stand-in `wl-paste` offers a PNG image, `WAYLAND_DISPLAY` is set, and the person presses `\i` in `journals/2026_12_20.md` of a copy of the LSP fixture garden
- **THEN** `assets/image_<ms>_0.png` holds the image the stand-in offered, and the line holds `![image.png](../assets/image_<ms>_0.png)` after the cursor

#### Scenario: A garden without an assets folder

- **WHEN** the garden has no `assets/` folder and the person runs `:Lsg image` with an image on the clipboard
- **THEN** the plugin creates `assets/` and saves the image there

#### Scenario: Text on the clipboard

- **WHEN** the stand-in `wl-paste --list-types` lists only `text/plain`
- **THEN** the plugin warns that the clipboard holds no image, the buffer is unchanged and `assets/` holds no new file

#### Scenario: No clipboard tool

- **WHEN** neither `WAYLAND_DISPLAY` nor `DISPLAY` is set on Linux
- **THEN** the plugin warns, naming `wl-paste`, `xclip`, `pngpaste` and `powershell.exe`, and the buffer is unchanged

### Requirement: Add any file to assets/ from the command line

`:Lsg asset <path>` SHALL add the file at `<path>` to the current Logseq graph buffer's garden as Logseq 0.10.15's `/Upload an asset` command does ([commands.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L236-L240)). It SHALL expand a leading `~/`, expand nothing else, and make the path absolute from Neovim's current folder, run `lsg.addAsset` with the buffer's URI and that path, and put the answer's `link` after the cursor, as `p` puts text, leaving the cursor on the link's last character, in one undo step. The words after `asset` SHALL form one path, joined by single spaces, and a space written `\ ` SHALL count as part of the path. The command line SHALL complete the path with Neovim's file-name completion. With no path, `:Lsg asset` SHALL type `:Lsg asset ` on the command line, and `:Lsg <Tab>` SHALL list `asset`.

In a Logseq graph buffer, `<localleader>U` SHALL type `:Lsg asset ` on the command line, with the which-key description `Upload an asset (any file to assets/)`. Logseq names the command Upload an asset, which gives the key its mnemonic. When the server refuses, the plugin SHALL show the server's message and leave the buffer unchanged.

#### Scenario: Add a PDF to a journal

- **WHEN** the person runs `:Lsg asset ~/Downloads/report.pdf` in `journals/2026_12_20.md` of a copy of the LSP fixture garden, and the file exists
- **THEN** `assets/report_<ms>_0.pdf` holds the file, and the line holds `![report.pdf](../assets/report_<ms>_0.pdf)` after the cursor

#### Scenario: The key types the command

- **WHEN** the person presses `\U` in a page of the garden
- **THEN** the command line reads `:Lsg asset `, and `<Tab>` completes file names

#### Scenario: A name with a space and a bracket

- **WHEN** the person runs `:Lsg asset /elsewhere/My\ photo\ [1].png`, and that file exists
- **THEN** the line holds `![My photo [1].png](../assets/My_photo_[1]_<ms>_0.png)`, and the bracket is not read as a pattern

#### Scenario: A file that does not exist

- **WHEN** the person runs `:Lsg asset /nowhere/missing.pdf`
- **THEN** the plugin warns with the server's message, and the buffer and `assets/` are unchanged

### Requirement: Add a dropped file to assets/

In a Logseq graph buffer, while the `paste_link` option is on, as it is by default, a paste through `vim.paste` in Normal mode of one line that names an existing regular file SHALL add that file as `:Lsg asset` does, in place of the text, as Logseq 0.10.15 adds a file dropped on a block or pasted ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2686-L2713), [paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L219-L228)). A terminal delivers a dropped file, and a file copied in many file managers, as a paste of its path, so this is how a drop reaches Neovim. The approach is img-clip.nvim's ([plugin/img-clip.lua at 99848da](https://github.com/HakonHarnes/img-clip.nvim/blob/99848daf801789dbebe2192b475eb887d375002c/plugin/img-clip.lua)), which wraps `vim.paste` to embed a dropped image, in Normal mode by default.

The line SHALL count as a file when, with surrounding spaces and one pair of surrounding quotes removed, it is a `file://` URI, an absolute path, or a path that starts with `~/`, and the file it names exists; a terminal's backslash before a space or other character SHALL be removed when the line as written names no file. Any other paste, a paste of a relative path, a paste of more than one line, a paste in Insert mode and a paste into the command line SHALL go in as Neovim pastes it.

#### Scenario: Drop a file on the terminal

- **WHEN** the person is in Normal mode in a page of the garden and the terminal pastes `/home/me/Downloads/notes.docx` through `vim.paste`, and that file exists
- **THEN** `assets/notes_<ms>_0.docx` holds the file and the line holds `[notes.docx](../assets/notes_<ms>_0.docx)` after the cursor

#### Scenario: A file URI with %20

- **WHEN** the terminal pastes `file:///home/me/My%20photo.png` in Normal mode and the file exists
- **THEN** the line holds `![My photo.png](../assets/My_photo_<ms>_0.png)`

#### Scenario: Two lines that each name a file

- **WHEN** the terminal pastes two lines, each the path of an existing file, in Normal mode
- **THEN** the two lines go in as text, and `assets/` is unchanged

#### Scenario: A path pasted while typing

- **WHEN** the person is in Insert mode and the terminal pastes the path of an existing file
- **THEN** the path goes in as text, and `assets/` is unchanged

### Requirement: Paste a video or tweet URL as an embed

In a Logseq graph buffer, when a person puts or pastes text that is a video URL or a tweet URL, with nothing selected, the plugin SHALL write the embed Logseq 0.10.15 writes, in one change:

- `{{video url}}` for a URL that one of Logseq's YouTube, Loom, Vimeo or Bilibili patterns matches;
- `{{twitter url}}` for a URL that starts with `https://twitter.com` or `https://x.com`.

The text SHALL be one line that starts with `http://` or `https://`, which Logseq's `url?` test needs, and the match SHALL be case-sensitive, as Logseq's is. Every other text SHALL go in as Neovim puts it.

The rule SHALL apply to `p` and `P` in Normal mode with a characterwise register, in a Markdown buffer of a garden while the `editing` option is on, leaving the register as it was, with a count putting the embed that many times and `.` repeating the put. It SHALL also apply to a paste of one line through `vim.paste`, which the terminal's paste reaches, in Insert, Normal or Replace mode, in a buffer the `logseq_gardener` client is attached to, while the `paste_link` option is on, as it is by default; a paste into the command line SHALL stay as it is. `paste_link = false` turns off the terminal's paste only, not `p` and `P`. A `p` or `P` with a linewise or blockwise register SHALL do what it did before.

Logseq 0.10.15 does this in `wrap-macro-url` ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L49-L57)), called from `paste-copied-text` ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L164-L166)), and matches a video with `get-matched-video` ([text.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/text.cljs#L12-L23)). The embed is plain text and decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A YouTube URL put with p

- **WHEN** a line reads `- Watch` and a space, register `a` holds `https://www.youtube.com/watch?v=dQw4w9WgXcQ`, and the person presses `"ap` on the last character
- **THEN** the line reads `- Watch {{video https://www.youtube.com/watch?v=dQw4w9WgXcQ}}`
- **AND** register `a` still holds the bare URL

#### Scenario: An X URL put with P

- **WHEN** a line reads `- See it`, the register holds `https://x.com/logseq/status/1`, and the person presses `P` on `i`
- **THEN** the line reads `- See {{twitter https://x.com/logseq/status/1}}it`

#### Scenario: The terminal's paste

- **WHEN** the person is in Insert mode at the end of `- Watch` and a space, and the terminal pastes `https://youtu.be/dQw4w9WgXcQ` through `vim.paste`
- **THEN** the line reads `- Watch {{video https://youtu.be/dQw4w9WgXcQ}}`

#### Scenario: Repeat and undo

- **WHEN** the person puts a tweet URL with `p` and presses `.`
- **THEN** the line holds the embed twice
- **AND** `u` removes one put at a time

#### Scenario: A URL Logseq does not wrap

- **WHEN** the register holds `https://example.com` or `youtube.com/watch?v=dQw4w9WgXcQ`, and the person presses `p`
- **THEN** the text goes in as written

#### Scenario: A linewise register

- **WHEN** the register holds a video URL as a whole line, and the person presses `p`
- **THEN** the URL goes in on a new line, as before

### Requirement: Continue a block on a new line with Shift+Enter

Unless the option `editing` is `false`, `<S-CR>` and `<M-CR>` in insert mode in a Logseq graph buffer SHALL write a new line that continues the block under the cursor, indented two spaces further than the line that holds the block's bullet, with no bullet. With the completion menu open, in a code fence, or above the first block, the keys SHALL keep their own meaning.

#### Scenario: A block at the top level

- **WHEN** the buffer holds `- Apple`, the cursor is at the end of the line, and the user presses `<S-CR>` and types `more`
- **THEN** the buffer holds `- Apple` and `  more`

#### Scenario: A nested block

- **WHEN** the cursor is at the end of `\t- Pear` and the user presses `<M-CR>` and types `more`
- **THEN** the buffer holds `\t- Pear` and `\t  more`

#### Scenario: A line that already continues a block

- **WHEN** the cursor is at the end of `  more` under `- Apple` and the user presses `<S-CR>` and types `again`
- **THEN** the new line is `  again`

#### Scenario: Enter still starts a block

- **WHEN** the cursor is at the end of `- Apple` and the user presses Enter and types `Pear`
- **THEN** the buffer holds `- Apple` and `- Pear`

### Requirement: The `strikethrough` option turns the line through finished tasks on or off

Logseq 0.10.15 draws a line through the first line of a `DONE`, `CANCELED` or `CANCELLED` block ([`common.css`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/common.css#L216-L221)). `lsg lsp` marks the tokens on that line with the `deprecated` modifier, and Neovim draws that modifier with a line through it. When `strikethrough` is `true`, the default, the plugin SHALL leave `@lsp.mod.deprecated.markdown` as Neovim defines it, so Neovim draws the line. When `strikethrough` is `false`, the plugin SHALL define `@lsp.mod.deprecated.markdown` as an empty group with `default = true`, and define it again after each `ColorScheme` event, so Neovim draws the finished task's first line without the line through it. The `@lsp.mod.deprecated` groups of other file types SHALL keep the line.

#### Scenario: A finished task with the defaults

- **WHEN** Neovim opens `pages/Recipes.md` in the fixture Logseq graph with the plugin's defaults, and the test adds the line `- DONE Weigh the flour`
- **THEN** the server marks the line's tokens `deprecated`, and `@lsp.mod.deprecated.markdown` resolves to a group with strikethrough

#### Scenario: A finished task with the option off

- **WHEN** Neovim opens `pages/Recipes.md` in the fixture Logseq graph after `setup` runs with `strikethrough = false`, and the test adds the line `- DONE Weigh the flour`
- **THEN** the server marks the line's tokens `deprecated`, `@lsp.mod.deprecated.markdown` resolves to a group without strikethrough, and `@lsp.mod.deprecated.rust` still resolves to a group with strikethrough

### Requirement: Switch display settings while Neovim runs

The plugin SHALL let a person switch the line through finished tasks, Logseq's highlights and the page counts on namespace pages while Neovim runs:

- When `require("snacks")` succeeds, `setup` SHALL register a `Snacks.toggle` for each, with the ids `lsg_strikethrough`, `lsg_highlight` and `lsg_codelens`. Without snacks.nvim, `setup` SHALL register no toggle, and each key below SHALL flip its setting directly and report the new state in a notification.
- In a Logseq graph buffer, the plugin SHALL map the key actions `toggle_strikethrough` to `<leader>uX` and `toggle_highlight` to `<leader>uH` by default, and `toggle_codelens` to no key. Each key SHALL flip its switch, through `Snacks.toggle` when snacks.nvim is installed.
- `lsg_strikethrough` and `lsg_highlight` SHALL change the setting for every buffer and keep it after a `ColorScheme` event. When a person turns `lsg_strikethrough` back on, the plugin SHALL restore `@lsp.mod.deprecated.markdown` as it was before the switch went off, and turning `lsg_highlight` back on SHALL do the same for `LsgHighlight`. `lsg_codelens` SHALL switch the page counts on namespace pages in the current buffer.

#### Scenario: Toggle ids with snacks.nvim

- **WHEN** LazyVim with snacks.nvim opens `pages/Recipes.md` in the fixture Logseq graph
- **THEN** `Snacks.toggle.get` returns a toggle for `lsg_codelens`, `lsg_highlight` and `lsg_strikethrough`

#### Scenario: `<leader>uX` and `<leader>uH` turn the strikethrough and the highlight off and back on

- **WHEN** a person presses `<leader>uX` twice and then `<leader>uH` twice in that buffer
- **THEN** `@lsp.mod.deprecated.markdown` has no strikethrough after the first `<leader>uX` and has it again after the second, and `LsgHighlight` is empty after the first `<leader>uH` and has Logseq's pale yellow background again after the second

#### Scenario: Zen switches settings while it is open

- **WHEN** `Snacks.zen` opens with `toggles = { lsg_codelens = false, lsg_strikethrough = false }` and then closes
- **THEN** the page counts are off and finished tasks show no line while Zen is open, and both are on again after it closes

### Requirement: Step between the Logseq links in a buffer

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL set `]r` and `[r` in normal and visual mode. `]r` SHALL move to the next Logseq link and `[r` to the previous one, and each SHALL select the whole link in characterwise visual mode, the same text `ar` selects. The plugin SHALL get the links from the server's `lsg.links` command, which SHALL list in document order each page reference, tag, block reference, page that a property value names, and the reference inside `{{embed …}}` and inside the parentheses of `[label](…)`. A nested reference SHALL be listed once, at the outer link. The list SHALL leave out a block's own `id::` value, property keys, planning dates and anything in a code block or inline code.

In visual mode the step SHALL start from the start of the selection, and in normal mode from the cursor. Next SHALL be the first link that starts after that column and previous the last link that starts before it. A count SHALL step that many links. Past the last or first link, the key SHALL wrap around and say so when `'wrapscan'` is set, and otherwise stay where it is and say there is no next or previous link. In a buffer with no link, the key SHALL say that the buffer has no Logseq link and change nothing. Stepping SHALL never change the buffer or open a page.

`setup()` SHALL accept `keys.link_next` and `keys.link_previous`, where `false` leaves the key unset, and each key SHALL have a which-key description.

Logseq has no key for stepping between links, so the keys have no Logseq behavior to match. The keys visit links the server already finds, so they add no page to what lsg knows, offers, shows or publishes.

#### Scenario: Step forward and back with the link selected

- **GIVEN** the line `Eat [[Apple]] with #sweet and ((66f1a2b0-0000-4000-8000-000000000002))` and the cursor on `Eat`
- **WHEN** the user presses `]r`, `]r`, `]r`, then `[r`
- **THEN** the selection is `[[Apple]]`, then `#sweet`, then `((66f1a2b0-0000-4000-8000-000000000002))`, then `#sweet`, and the buffer is unchanged

#### Scenario: A labelled link and an embed are visited at their reference

- **WHEN** the user presses `]r` before `[the pear page]([[Fruit/Pear]])` and then before `{{embed [[Fruit]]}}`
- **THEN** the selection is `[[Fruit/Pear]]`, then `[[Fruit]]`

#### Scenario: A nested link is visited once

- **WHEN** the user presses `]r` before `[[Fruit [[Apple]]]]` and then again
- **THEN** the first selection is `[[Fruit [[Apple]]]]` and the second is the next link after it

#### Scenario: Unicode and concealed links

- **GIVEN** `conceallevel=2` and the line `Café [[Crème brûlée]] [[Ünïcode]]`
- **WHEN** the user presses `]r` twice
- **THEN** the selection is `[[Crème brûlée]]`, then `[[Ünïcode]]`

#### Scenario: Code is not a link

- **GIVEN** a fenced code block holding `[[Not a link]]` and the inline code `` `#nope` ``
- **WHEN** the user presses `]r` from above them
- **THEN** neither is selected

#### Scenario: Wrap at the last link

- **GIVEN** `'wrapscan'` is set and the last link is selected
- **WHEN** the user presses `]r`
- **THEN** the first link in the buffer is selected and lsg says it wrapped to the first link

#### Scenario: No wrap

- **GIVEN** `'nowrapscan'` and the last link is selected
- **WHEN** the user presses `]r`
- **THEN** the selection is unchanged and lsg says there is no next Logseq link

#### Scenario: A buffer with no link

- **WHEN** the user presses `]r` in a page with no link
- **THEN** the mode and cursor are unchanged and lsg says the buffer has no Logseq link

#### Scenario: Keys set to false

- **WHEN** `setup` runs with `keys = { link_next = false, link_previous = false }`
- **THEN** `]r` and `[r` are not mapped in a Logseq buffer, and Neovim's own keys keep working

### Requirement: Open a link by clicking it

In a buffer the `lsg lsp` client is attached to, the plugin SHALL set the `link_click` key, `<LeftRelease>` by default, in normal mode. When the left mouse button comes up over a page link, a tag, a page-valued property or a block reference, the plugin SHALL open its target as go to definition does, so `Ctrl-o` returns to the click. A click on plain text, past the end of a line or on a block's own `id::` value, a drag, a click in insert mode and a click in a window with `'winfixbuf'` set SHALL only do what Neovim does without the plugin. `keys = { link_click = false }` SHALL leave the click unset.

#### Scenario: A click on a link opens its page

- **WHEN** the person clicks `[[Malus]]`, an alias of `Fruit/Apple`, on pages/Recipes.md
- **THEN** the window shows pages/Fruit___Apple.md, and `Ctrl-o` returns to the line of the click

#### Scenario: A click on a tag or a labelled link

- **WHEN** the person clicks `#[[multi word]]`, or `[[Fruit/Pear]]` inside `[the pear page]([[Fruit/Pear]])`
- **THEN** the window shows that page's file

#### Scenario: A click on a block reference

- **WHEN** the person clicks `((66f1a2b0-0000-4000-8000-000000000002))`
- **THEN** the window shows the page that holds the block

#### Scenario: A click elsewhere only places the cursor

- **WHEN** the person clicks plain text, or past the end of a line that ends in a link
- **THEN** the cursor moves and the window still shows pages/Recipes.md

#### Scenario: A drag that starts on a link

- **WHEN** the person presses the button on `[[Malus]]`, drags along the line and releases it
- **THEN** Neovim is in visual mode with the text selected, and the window still shows pages/Recipes.md

#### Scenario: A window with winfixbuf

- **WHEN** the window has `'winfixbuf'` set and the person clicks `[[Malus]]`
- **THEN** the cursor moves to the link, no error shows, and the window still shows pages/Recipes.md

### Requirement: Open a link in a split

In a buffer the `lsg lsp` client is attached to, the plugin SHALL set the `link_split` key, `<localleader>s` by default, and `:Lsg split`. Each SHALL open the target of the page link, tag, page-valued property or block reference under the cursor, as go to definition finds it, in a new window to the right of the current one, and put the cursor in that window. A link to a page with no file SHALL open a new buffer at the path Logseq would create. `Ctrl-o` in the new window SHALL return to the link. With no link under the cursor, or when the server finds no target, no window SHALL open. The plugin SHALL also set the `link_shift_click` key, `<S-LeftMouse>` by default, which places the cursor where the click landed and does the same when the click lands on a link. The link menu SHALL offer the split with its key.

#### Scenario: The key on a page link

- **WHEN** the cursor is on `[[Malus]]`, an alias of `Fruit/Apple`, on pages/Recipes.md and the person presses `\s`
- **THEN** a window to the right shows pages/Fruit___Apple.md with the cursor in it, the first window still shows pages/Recipes.md, and `Ctrl-o` in the new window returns to pages/Recipes.md

#### Scenario: A page with no file

- **WHEN** the cursor is on `[[Fruit/Quince]]`, which has no file, and the person presses `\s`
- **THEN** a window to the right shows a new buffer for pages/Fruit___Quince.md

#### Scenario: A block reference

- **WHEN** the cursor is on `((66f1a2b0-0000-4000-8000-000000000002))` and the person runs `:Lsg split`
- **THEN** a window to the right shows the page that holds the block

#### Scenario: Plain text

- **WHEN** the cursor is on plain text and the person presses `\s`
- **THEN** no window opens

#### Scenario: A Shift-click

- **WHEN** the person Shift-clicks `#[[multi word]]`
- **THEN** a window to the right shows pages/multi word.md

#### Scenario: A Shift-click on plain text

- **WHEN** the person Shift-clicks plain text
- **THEN** the cursor moves there and no window opens

### Requirement: Open a PDF highlight at its page with gx

In a Logseq graph buffer, the plugin SHALL map `gx` in Normal mode, the `open_link` key, to open each link under the cursor as Neovim's own `gx` does, except a `file:` URI of a `.pdf` file followed by `#page=<n>`, such as the server's link for a PDF highlight. For that link the plugin SHALL start a PDF reader at page `<n>`:

- the command the `pdf_reader` option gives, a list of arguments in which `{file}` becomes the PDF's path and `{page}` the page number; or, when the option is unset,
- on Linux, the reader that `xdg-mime query default application/pdf` names, when it is one the plugin knows, with that reader's page flag: Papers, Evince, zathura, Okular, sioyek, or Firefox, Chromium or Google Chrome given the `#page` URI.

When the cursor is also on another of the server's links, such as a link to a file in the highlight's text, `gx` SHALL open that link alone.

When no reader is found, the plugin SHALL open the PDF with `vim.ui.open` and notify `Opened <file name>; the highlight is on page <n>`. Setting `keys.open_link = false` SHALL leave Neovim's own `gx`.

#### Scenario: gx on a highlight in Papers

- **WHEN** the desktop's PDF reader is Papers and the cursor is on a highlight block whose link targets `file:///g/assets/paper.pdf#page=3`, and the reader presses `gx`
- **THEN** the plugin runs `papers --page-index=3 /g/assets/paper.pdf`

#### Scenario: A reader the plugin doesn't know

- **WHEN** the default PDF reader is unknown and the reader presses `gx` on the same link
- **THEN** the PDF opens with `vim.ui.open` and a notice says the highlight is on page 3

#### Scenario: pdf_reader set

- **WHEN** `pdf_reader = { "zathura", "-P", "{page}", "{file}" }` and the reader presses `gx` on the same link
- **THEN** the plugin runs `zathura -P 3 /g/assets/paper.pdf`

#### Scenario: Any other link

- **WHEN** the reader presses `gx` on a link to a web page or to an image in `assets/`
- **THEN** the link opens with `vim.ui.open`, as with Neovim's own `gx`

#### Scenario: A link in a highlight's text

- **WHEN** a highlight block reads `- Read [the paper](../assets/paper.pdf) again` and the reader presses `gx` with the cursor on `the paper`
- **THEN** the plugin opens `assets/paper.pdf` with `vim.ui.open`, and starts no reader at the highlight's page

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

### Requirement: Replace the block reference under the cursor

In a Logseq graph buffer, `<localleader>rt` and `:Lsg replace text` SHALL apply the server's `Replace with text` action on the cursor, and `<localleader>re` and `:Lsg replace embed` SHALL apply `Replace with embed`. which-key SHALL name `<localleader>r` `replace`. When the server offers no such action, the plugin SHALL change nothing and say `No block reference under the cursor`. `:Lsg replace` SHALL complete `text` and `embed`. The `\l` menu SHALL show `\rt` and `\re` beside the two actions.

#### Scenario: Replace a reference with the block's text

- **WHEN** the cursor is on `((66f1a2b0-0000-4000-8000-000000000001))` in `- Compare ((66f1a2b0-0000-4000-8000-000000000001)) here` and the user presses `\rt`
- **THEN** the line reads `- Compare An apple is red or green. here`

#### Scenario: Replace a reference with an embed

- **WHEN** the cursor is on the same reference and the user presses `\re`
- **THEN** the line reads `- Compare {{embed ((66f1a2b0-0000-4000-8000-000000000001))}} here`

#### Scenario: Plain text

- **WHEN** the cursor is on plain text and the user presses `\rt`
- **THEN** the buffer is unchanged and the plugin says `No block reference under the cursor`

### Requirement: Format a Logseq page on save

In a buffer with the `logseq_gardener` client, the plugin SHALL ask that client alone to format the buffer before each save, with a timeout of one second, when the `format` option is `true`, the default. The plugin SHALL do so whatever `vim.b.autoformat` and `vim.g.autoformat` say, so a config that turns off Markdown formatting on save still gets aligned tables in a Logseq graph. A Markdown buffer outside a Logseq graph SHALL keep the editor's own behavior.

The plugin SHALL register a `Snacks.toggle` with the id `lsg_format` and the name `Format Logseq Page on Save` when snacks.nvim is installed, and map the key action `toggle_format` to `<leader>uP` in a Logseq graph buffer by default, P for page. The switch SHALL change `format` for every buffer. Without snacks.nvim the key SHALL flip the setting and report the new state, as the other switches do.

#### Scenario: A clean LazyVim formats a table on save

- **WHEN** LazyVim with only the `lsg` plugin added opens a page of a disposable Logseq graph, the user types a ragged table inside a bullet and runs `:w`
- **THEN** the saved table is aligned, every other line is as typed, and a second `:w` changes nothing

#### Scenario: A config that turns off Markdown format on save

- **WHEN** the config adds a `FileType` autocommand that sets `vim.b.autoformat = false` for Markdown, and the user saves a page with a ragged table
- **THEN** the saved table is aligned

#### Scenario: Markdown outside a garden

- **WHEN** LazyVim saves a Markdown file outside a Logseq graph that holds a ragged table
- **THEN** the `lsg` plugin formats nothing, and LazyVim's own formatters run as they would without the plugin

#### Scenario: Turn format on save off

- **WHEN** the user presses `<leader>uP` in a Logseq graph buffer and saves a page with a ragged table
- **THEN** the file is saved as typed, and `Snacks.toggle.get("lsg_format")` reports off

### Requirement: Route conform.nvim to `lsg lsp` in a Logseq graph buffer

When `keep_format` is `true` and conform.nvim is installed, the plugin SHALL make conform format a Logseq graph buffer with the `logseq_gardener` client alone, by wrapping conform's `formatters_by_ft.markdown` entry in a function that returns no formatter and the client's name in such a buffer, and the original entry in any other buffer. Wrapping SHALL happen once, however many times the client attaches. So LazyVim's `<leader>cf` SHALL align a graph buffer's tables and run no other Markdown formatter there.

#### Scenario: `<leader>cf` in a graph buffer

- **WHEN** LazyVim with the `lang.markdown` extra opens a tab-indented page holding a ragged table and the user presses `<leader>cf`
- **THEN** the table is aligned and every tab stays

#### Scenario: `<leader>cf` outside a graph

- **WHEN** the same LazyVim opens a Markdown file outside a Logseq graph
- **THEN** `require("conform").list_formatters_to_run()` lists the formatters LazyVim's Markdown extra configures

### Requirement: Turn a selection into a Markdown link

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL set the `link_selection` key, `<localleader>l` in visual mode by default, with the which-key description `Link the selection`. The key SHALL run `:Lsg link` on the selection. `:Lsg link` with a range SHALL act on the last visual selection, and SHALL write the link in one change:

- a selection that is a URL with a scheme and `://`, a `[[page]]` reference or a `((block))` reference becomes `[](selection)`, and the cursor goes between the brackets;
- any other selection becomes `[selection]()`, and the cursor goes between the parentheses.

`:Lsg link` with no range SHALL write `[]()` after the cursor's position, as Insert mode would at the cursor, and put the cursor between the brackets. In each case Neovim SHALL then be in Insert mode. A selection over more than one line, a linewise selection and a block selection SHALL change nothing and say to select text on one line.

Logseq 0.10.15 does the same with `mod+l` ([config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L340-L341), [editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L170-L192), [config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L253-L303)). Insert mode is the LazyVim form of Logseq's editing cursor. The link is plain text and decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Selected text becomes the label

- **WHEN** a line reads `- Read the guide today`, the person selects `the guide` with `v` and presses `\l`, then types `https://example.com`
- **THEN** the line reads `- Read [the guide](https://example.com) today`

#### Scenario: A selected URL becomes the target

- **WHEN** a line reads `- See https://example.com/a?b=1 now`, the person selects the URL and presses `\l`, then types `Example`
- **THEN** the line reads `- See [Example](https://example.com/a?b=1) now`

#### Scenario: A selected page reference becomes the target

- **WHEN** the person selects `[[Fruit/Apple]]` and presses `\l`
- **THEN** the selection reads `[]([[Fruit/Apple]])`, and Neovim is in Insert mode between the brackets

#### Scenario: No selection

- **WHEN** the cursor is on the `x` of `- x` and the person runs `:Lsg link`
- **THEN** the line reads `- x[]()`, and Neovim is in Insert mode between the brackets

#### Scenario: One undo

- **WHEN** the person turns `the guide` into a link, presses `Esc` and then `u`
- **THEN** the line reads `- Read the guide today`

#### Scenario: A selection over two lines

- **WHEN** the person selects from one line into the next and presses `\l`
- **THEN** the buffer is unchanged, Neovim stays in Normal mode, and Neovim says to select text on one line

### Requirement: Bold, italicize, highlight and strike a selection

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL set these keys in visual mode by default, under a which-key group named `format` at `<localleader>f`:

| Key name | Default key | Description | Runs | Marker |
|---|---|---|---|---|
| `bold` | `<localleader>fb` | `Bold the selection` | `:Lsg bold` | `**` |
| `italic` | `<localleader>fi` | `Italicize the selection` | `:Lsg italic` | `*` |
| `highlight` | `<localleader>fh` | `Highlight the selection` | `:Lsg highlight` | `==` |
| `strike` | `<localleader>fs` | `Strike through the selection` | `:Lsg strike` | `~~` |

Each subcommand with a range SHALL act on the last visual selection and change the line in one change that `u` undoes:

- the selection SHALL first lose the whitespace at its ends, the characters JavaScript's `trim` removes, as the live view does;
- when the marker sits just before and just after what remains, the subcommand SHALL remove both markers;
- otherwise the subcommand SHALL write the marker before and after it.

Afterwards Neovim SHALL be in Normal mode with the cursor on the last character of the text, and the `'<` and `'>` marks SHALL be on the text, so `gv` selects it again. When no text remains after the whitespace comes off, and when the subcommand has no range, it SHALL write the marker twice, where the selection ended or after the cursor's position, and start Insert mode between the two. A selection over more than one line, a linewise selection and a block selection SHALL change nothing and say to select text on one line.

Logseq 0.10.15 does the same with `mod+b`, `mod+i`, `mod+shift+h` and `mod+shift+s` ([config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L220-L231), [editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L131-L163), [config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L196-L241)), and the live view's block editor writes the same text. The markers are plain text and decide no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Bold a word

- **WHEN** a line reads `- Read the guide today`, and the person selects `guide` with `v` and presses `\fb`
- **THEN** the line reads `- Read the **guide** today`, Neovim is in Normal mode on the `e` of `guide`, and `gv` selects `guide`

#### Scenario: The same key takes the markers off

- **WHEN** a line reads `- Read the **guide** today`, and the person selects `guide` and presses `\fb`
- **THEN** the line reads `- Read the guide today`

#### Scenario: Each key writes its marker

- **WHEN** the person selects `guide` in `- Read the guide today` and presses `\fi`, `\fh` or `\fs`
- **THEN** the line reads `- Read the *guide* today`, `- Read the ==guide== today` or `- Read the ~~guide~~ today`

#### Scenario: Spaces at the ends stay outside

- **WHEN** the person selects `guide ` with its trailing space and presses `\fb`
- **THEN** the line reads `- Read the **guide** today`

#### Scenario: Bold and italic

- **WHEN** the person selects `guide`, presses `\fi`, then `gv` and `\fb`
- **THEN** the line reads `- Read the ***guide*** today`

#### Scenario: Italics inside bold take a marker off

- **WHEN** the line reads `- Read the **guide** today`, and the person selects `guide` and presses `\fi`
- **THEN** the line reads `- Read the *guide* today`, because the `*` on each side reads as the italics marker, as it does in Logseq

#### Scenario: A selection of only spaces

- **WHEN** a line reads `- a  b`, and the person selects the two spaces, presses `\fb` and types `z`
- **THEN** the line reads `- a  **z**b`, and Neovim is in Insert mode

#### Scenario: No selection

- **WHEN** the cursor is on the `x` of `- x` and the person runs `:Lsg bold`, then types `y`
- **THEN** the line reads `- x**y**`, and Neovim is in Insert mode

#### Scenario: One undo

- **WHEN** the person bolds `guide` and presses `u`
- **THEN** the line reads `- Read the guide today`

#### Scenario: A selection over two lines

- **WHEN** the person selects from one line into the next and presses `\fb`
- **THEN** the buffer is unchanged, Neovim is in Normal mode, and a message says to select text on one line

### Requirement: Paste a URL over a selection to make a Markdown link

In a buffer the `logseq_gardener` client is attached to, when a person pastes over a characterwise selection on one line, the plugin SHALL write a Markdown link in one change, as Logseq 0.10.15 does, leaving any spaces at either end of the selection outside the link:

- pasting a URL over selected text that is not a URL SHALL write `[text](url)`;
- pasting one line of text that is not a URL over a selected URL SHALL write `[text](url)`.

A URL here is one line with no spaces that starts with `http://`, `https://`, `ftp://`, `ws://`, `wss://` or `file://`, the schemes whose URLs have an origin in Electron's Chromium, which is Logseq's test. The paste SHALL replace the selection as Neovim does, with no link, when both the pasted text and the selection are URLs, when either is a URL and the selection lies inside a Markdown link already on the line, when the pasted text has more than one line, and when the selection is linewise, blockwise or over more than one line. After a link is written the cursor SHALL be on its closing `)` in Normal mode.

The rule SHALL apply to a paste through `vim.paste`, which the terminal's paste reaches, while the `paste_link` option is on, as it is by default, and to the `paste` and `paste_before` keys, `p` and `P` in visual mode by default, with a characterwise register and no count. Every other `p` or `P` SHALL run the visual-mode mapping that the key had outside the buffer, such as yanky.nvim's, or Vim's own key when it had none, with the same register and count.

Logseq 0.10.15 does this in `paste-copied-text` ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L118-L146)), trims the selection in `get-selection-and-format` ([editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L106-L129)), with `html-link-format!` ([editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L170-L199)) and tests a URL with `url?` ([util.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util.cljs#L82-L91)). The link is plain text and decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A URL pasted over text

- **WHEN** a line reads `- Read the guide today`, the `+` register holds `https://example.com`, and the person selects `the guide` with `v` and presses `p`
- **THEN** the line reads `- Read [the guide](https://example.com) today`

#### Scenario: Text pasted over a URL

- **WHEN** a line reads `- See https://example.com now`, the register holds `Example`, and the person selects the URL and presses `p`
- **THEN** the line reads `- See [Example](https://example.com) now`

#### Scenario: The terminal's paste

- **WHEN** the person selects `the guide` and the terminal pastes `https://example.com` through `vim.paste`
- **THEN** the line reads `- Read [the guide](https://example.com) today`

#### Scenario: Spaces at the ends of the selection

- **WHEN** the person selects `the ` with `vaw` in `- Read the guide today` and pastes `https://example.com`
- **THEN** the line reads `- Read [the](https://example.com) guide today`

#### Scenario: A URL pasted over a URL

- **WHEN** the person selects `https://a.example` and pastes `https://b.example`
- **THEN** the selection is replaced by `https://b.example`

#### Scenario: A URL pasted inside a link

- **WHEN** a line reads `- [old](https://a.example)`, and the person selects `old` and pastes `https://b.example`
- **THEN** the line reads `- [https://b.example](https://a.example)`, as Neovim's paste writes it

#### Scenario: Ordinary text

- **WHEN** the person selects `the guide` and presses `p` with `book` in the register
- **THEN** the line reads `- Read book today`, as before

#### Scenario: One undo

- **WHEN** the person pastes a URL over `the guide` and presses `u`
- **THEN** the line reads `- Read the guide today`

#### Scenario: The person's own p mapping

- **WHEN** another plugin maps `p` in visual mode and the person presses `p` over text with `book` in the register
- **THEN** that plugin's mapping runs

### Requirement: Search the text of a namespace's pages

`:Lsg search [name]` SHALL run `lsg.journalFiles` with `{ "range": name }` when the name is a range of journal dates as that command reads one, such as `2026-12`, and open the grep picker on the answer's files, titled with `Search` and the answer's name. Otherwise it SHALL run `lsg.namespaceFiles` with the name, or with the current buffer's document when no name is given, and SHALL open the snacks.nvim grep picker limited to the answer's files, titled with `Search` and the page's name. The command line SHALL complete the name with the server's `lsg.pageNames` answer, as `:Lsg page` does. When snacks.nvim is not installed, or on Windows when the files' paths would not fit on `rg`'s command line, which Windows limits to 32,767 characters, it SHALL ask for the text with `vim.ui.input`, search the files for it, and put each match in the quickfix list. When `lsg.namespaceFiles` answers null for the current buffer's document, it SHALL run `lsg.journalFiles` with that document and the same `up`, and search the answer's files, so `\/` on a journal searches the journal's month, `1\/` its year and `2\/` every journal. When both answer null it SHALL say that the page has no namespace to search, when the server answers null for a range, such as `2026-02-30`, it SHALL say that the text is not a range of journal dates, when a range has no journal files it SHALL say that no journal falls in the range, and when the answer has no files, it SHALL say that no page in that namespace has a file. `:Lsg <Tab>` SHALL list `search`.

When the client attaches, the plugin SHALL map `<localleader>/` in normal mode to `:Lsg search`, with the which-key description `Search this namespace or month`, under the action name `search` of the option `keys`. With a count, `<localleader>/` SHALL search the namespace that many levels above the current page, so `1\/` on `Fruit/Apple/Fuji` searches `Fruit/Apple` and `2\/` searches `Fruit`; a count past the top level searches the top level. The key's mnemonic: `/` starts a search in Vim, and `/` joins the parts of a namespaced page name. `<localleader>/` SHALL be a key that neither LazyVim nor its extras map; `mise run nvim:lazyvim-check` checks this for every default key.

#### Scenario: Search from a page in the namespace

- **WHEN** LazyVim opens `pages/Fruit___Apple.md` in a garden that also holds `pages/Fruit.md`, `pages/Fruit___Apple___Fuji.md` and `pages/Vegetables.md`, each holding the word `crisp`, and the user types `\/` then `crisp`
- **THEN** the grep picker lists the matches in `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md` and none in the other files

#### Scenario: Search a level up with a count

- **WHEN** LazyVim opens `pages/Fruit___Apple___Fuji.md` in that garden and the user types `2\/` then `crisp`
- **THEN** the grep picker lists the matches in `pages/Fruit.md`, `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`

#### Scenario: Search a namespace named on the command line

- **WHEN** the user types `:Lsg search fru<Tab>`, completes `Fruit`, presses Enter and types `crisp`
- **THEN** the grep picker lists the matches in `pages/Fruit.md`, `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`

#### Scenario: A month of journals named on the command line

- **WHEN** the garden holds `journals/2026_11_30.md`, `journals/2026_12_01.md` and `journals/2026_12_28.md`, each holding the word `crisp`, and the user runs `:Lsg search 2026-12` and types `crisp`
- **THEN** the grep picker, titled `Search journals 2026-12`, lists the matches in `journals/2026_12_01.md` and `journals/2026_12_28.md` and none in `journals/2026_11_30.md`

#### Scenario: A journal's month and year

- **WHEN** the user types `\/` in `journals/2026_12_28.md`, then `1\/`, and each time types `crisp`
- **THEN** the first picker lists the matches in the journals of December 2026, and the second the matches in every journal of 2026

#### Scenario: A page that is neither a namespace page nor a journal

- **WHEN** the user types `\/` in a buffer whose document has no title
- **THEN** Neovim says the page has no namespace to search and opens no picker

#### Scenario: Without snacks.nvim

- **WHEN** snacks.nvim is not installed and the user runs `:Lsg search Fruit` and answers `crisp`
- **THEN** the quickfix list holds the matches in the files under `Fruit`, and only those

### Requirement: Open the book with `:Lsg tutorial`

`:Lsg tutorial [lesson]` SHALL open the LazyVim Logseq book from a copy of the plugin's documentation graph at `stdpath("data")/lsg/docs`, in any buffer, whether or not a `logseq_gardener` client is attached. It SHALL find the documentation graph in the plugin's own folder, found from the path of its Lua module, and SHALL never write to that folder. With no lesson it SHALL open the book's front page; with a lesson number such as `05` it SHALL open the lesson page whose file name holds `___05-`, and the command line SHALL complete the lesson numbers. A modifier that places a window, `:vertical`, `:horizontal`, `:tab`, `:aboveleft`, `:belowright`, `:topleft` or `:botright`, SHALL open the page in a new window, as `:split` with that modifier does; otherwise the page SHALL replace the current buffer, as `:edit` with the same modifiers does. The command line SHALL complete the lesson numbers after such a modifier too. This requirement opens pages and decides nothing about which pages `lsg` knows, so the Logseq parity cases do not apply.

Before it opens the page, the command SHALL bring the copy up to the plugin's release. `stdpath("data")/lsg/docs-release` SHALL hold each file as the plugin last shipped it. For each file of the plugin's documentation graph that differs from the release folder:

- when the copy lacks the file, the copy SHALL take the plugin's text, whether or not the release changed it;
- when the copy's text equals the release folder's, the copy SHALL take the plugin's text;
- when the release folder lacks the file and the copy has its own text, such as a journal the reader wrote, the copy SHALL keep the reader's text;
- otherwise the command SHALL merge with `git merge-file --theirs`, the copy's file as ours, the release folder's as base and the plugin's as theirs; when the merge fails, the copy SHALL take the plugin's text.

A file in the release folder that the plugin no longer has SHALL leave the copy when the copy's text equals the release folder's. The release folder SHALL then hold the plugin's files. A file that a buffer holds with unsaved changes SHALL keep its copy and its release file until the next run.

#### Scenario: Open the book from a buffer outside a graph

- **WHEN** `:Lsg tutorial` runs in an empty buffer
- **THEN** the current buffer is the book's front page in `stdpath("data")/lsg/docs/pages/`, and a `logseq_gardener` client attaches with `stdpath("data")/lsg/docs` as its root

#### Scenario: Open a lesson beside the page

- **WHEN** `:vertical Lsg tutorial 05` runs with a page open
- **THEN** a new window on the right shows lesson 05 from the copy, and the page stays in the first window

#### Scenario: Review the book's deck in the copy

- **WHEN** `:Lsg tutorial` opens the front page and the user reviews a card of the book's deck with `\f` and scores it
- **THEN** the lesson in `stdpath("data")/lsg/docs` holds the card's `card-` lines, and no page in the plugin's folder gains one

#### Scenario: Complete the lesson numbers

- **WHEN** a user types `:Lsg tutorial ` and presses Tab
- **THEN** the completion lists `01`, `02` and the other lesson numbers, and `:vertical Lsg tutorial ` completes them too

#### Scenario: The plugin's folder stays unchanged

- **WHEN** `:Lsg tutorial` opens the front page and the user adds a block and saves the page
- **THEN** the page in `stdpath("data")/lsg/docs` holds the block, and the same page in the plugin's folder is unchanged

#### Scenario: An update keeps the reader's change

- **WHEN** the reader added a line to a lesson in the copy, a new release changes another line of that lesson, and `:Lsg tutorial` runs
- **THEN** the lesson in the copy holds both the reader's line and the release's change

#### Scenario: A journal the reader wrote first

- **WHEN** the reader wrote today's journal in the copy, and a new release ships a journal for the same day
- **THEN** after `:Lsg tutorial` the copy's journal holds the reader's text

#### Scenario: A deleted page comes back

- **WHEN** the reader deleted a page from the copy and `:Lsg tutorial` runs
- **THEN** the copy holds the page again, with the release's text

#### Scenario: An update replaces an unchanged page

- **WHEN** the reader left a page unchanged and a new release changes it
- **THEN** after `:Lsg tutorial` the copy's page equals the new release's

### Requirement: Find the plugin's help with `:help lsg`

The plugin SHALL ship `doc/lsg.txt`, a Vim help file. `:help lsg` SHALL open its introduction, which SHALL name `:Lsg tutorial` as the way to open the LazyVim Logseq book and give the documentation site's address. The file SHALL hold a tag for each `:Lsg` subcommand, written `:Lsg-<name>`; for each key the plugin sets with its defaults, written `lsg-<key>` with the key as the book writes it, such as `lsg-\jj` and `lsg-<Space>uX`; for the name of each entry of the `keys` option, written `lsg-keys.<name>`; and for each option of `require("lsg").setup()`, written `lsg-option-<name>`.

The file SHALL be generated: the plugin's defaults and its `:Lsg` subcommands decide which entries the file holds, and the docs graph gives their text. A key's text SHALL come from its page under `lsg/Keymap`, a subcommand's from the `:Lsg` command table of `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, and an option's from that page's list of options. `mise run nvim:help` SHALL write the file, and `mise run docs:check` SHALL fail when the file differs from what `mise run nvim:help` writes, when a key, subcommand or option has no text in the docs graph, and when a tag of the file does not open with `:help` after `:helptags`. This requirement describes help text and decides nothing about which pages `lsg` knows, so the Logseq parity cases do not apply.

#### Scenario: Open the help

- **WHEN** a user with the plugin installed runs `:help lsg`
- **THEN** a help window opens on the file's introduction, which names `:Lsg tutorial` and the documentation site

#### Scenario: Look up a key

- **WHEN** a user runs `:help lsg-\jj`
- **THEN** the help window shows `\jj`, the text of the key's page `lsg/Keymap/Backslash-jj`, and the key's name in the `keys` option, `journal_today`

#### Scenario: Look up a subcommand and an option

- **WHEN** a user runs `:help :Lsg-tutorial`, then `:help lsg-option-fold`
- **THEN** the first opens the entry for `:Lsg tutorial` and the second the entry for the `fold` option, each with its text from the How-To

#### Scenario: A new key without a key page

- **WHEN** a change adds a key to the plugin's defaults and no page under `lsg/Keymap` describes it
- **THEN** `mise run docs:check` fails and names the key

#### Scenario: The help file is out of date

- **WHEN** a key page's text changes and `doc/lsg.txt` does not
- **THEN** `mise run docs:check` fails and says to run `mise run nvim:help`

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

### Requirement: Open the page's file in its app or folder

`:Lsg open` and its key SHALL open the current page's file in the app the operating system uses for it, as Logseq 0.10.15's `mod+d mod+a` does ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L862-L867)). `:Lsg open folder` and its key SHALL show the file in its folder in the system's file manager, selected where the system can select it, as `mod+d mod+i` does ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L878-L883)). When the page has no file on disk, each SHALL warn `No file found`, as Logseq does, and open nothing. In the Journals view each SHALL act on the journal under the cursor, or on a linked reference on the page that holds it, as Logseq falls back to the page of the block being edited ([`util/page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/page.cljs#L14-L21)).

The action uses the file of the open buffer, so the page cases that decide which pages `lsg` knows reduce to whether that file exists: a page that only a link, a tag or a property names, an alias target and a namespace parent without a file each open as a buffer with no file, and warn. A journal follows the same rule.

#### Scenario: Open a page in its app

- **WHEN** `\o` is pressed in `pages/Neovim.md`
- **THEN** Neovim asks the system to open `pages/Neovim.md` with `vim.ui.open`

#### Scenario: Show a page in its folder on macOS

- **WHEN** `\O` is pressed in `pages/Neovim.md` on macOS
- **THEN** Finder shows the `pages` folder with `Neovim.md` selected

#### Scenario: A page with no file yet

- **WHEN** `\o` is pressed in a buffer that `:Lsg page New Idea` opened and that has not been saved
- **THEN** Neovim warns `No file found` and opens nothing

#### Scenario: A linked reference in the Journals view

- **WHEN** `\o` is pressed on a linked reference from `pages/Recipes.md` under a journal in the Journals view
- **THEN** Neovim opens `pages/Recipes.md` in its app

#### Scenario: The journal under the cursor in the Journals view

- **WHEN** `\o` is pressed on a line of the 2026-12-28 journal in the Journals view
- **THEN** Neovim opens `journals/2026_12_28.md` in its app

### Requirement: Copy the page's file path

`:Lsg path` and its key SHALL copy the full path of the current page's file to the unnamed register, and to the `+` register when Neovim has a clipboard, as Logseq 0.10.15's copy-current-file command does ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L869-L876)). When the page has no file on disk, it SHALL warn `No file found` and copy nothing. In the Journals view it SHALL copy the path of the journal under the cursor, or on a linked reference the path of the page that holds it.

#### Scenario: Copy a page's path

- **WHEN** `\yf` is pressed in `pages/lsg___How-To___Run-a-Release.md` of a graph at `~/garden`
- **THEN** the unnamed register holds the full path `~/garden/pages/lsg___How-To___Run-a-Release.md`, with `~` expanded

### Requirement: Neovim switches a task between to do and started

`\T`, the task key with Shift, and `:Lsg switch` SHALL run `lsg.switchTask` on the block under the cursor, or on the lines of a visual selection, so one key does what a click on Logseq's marker switch does. The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg switch` and its key, and say which markers it swaps and when the server changes nothing. `mise run lsp:nvim-check` SHALL run `:Lsg switch` on `- LATER Ideas` in the fixture garden and fail unless the line reads `- NOW Ideas`, and a second run writes `- LATER Ideas` again.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports that `:Lsg switch` wrote `- NOW Ideas` and then `- LATER Ideas`, and the task exits with status 0

#### Scenario: Put the started tasks of a selection back

- **WHEN** the user selects three `DOING` blocks with `V2j` and types `\T`
- **THEN** each of the three blocks reads `TODO`

### Requirement: Move a block to another page

`:Lsg move {page}`, at the cursor or with a line range, SHALL run `lsg.moveBlocks` with the page, so the block under the cursor, or each block of the range, goes with its children to the end of that page, as `Move blocks to another page` of `language-server` says. Both pages SHALL change in Neovim without being saved, as a rename with `<Space>cr` changes them, so `:wall` saves them and `u` in each page undoes its half of the move. After the move Neovim SHALL show the answer's title. A refusal SHALL show the server's warning and change nothing.

`<localleader>m`, m for move, SHALL type `:Lsg move ` on the command line in normal mode, and `:'<,'>Lsg move ` in visual mode, so the person types or completes the page name and presses Enter.

#### Scenario: Move a block with the key

- **WHEN** the cursor is on `- Peel four` in the fixture's `pages/Recipes.md`, the user types `\m`, then `Fruit` and Enter
- **THEN** the buffer of `pages/Recipes.md` no longer holds `- Peel four`, the buffer of `pages/Fruit.md` ends with it, and `:wall` writes both files

#### Scenario: Move a selection to a new page

- **WHEN** the user selects `- Pear tart` and `- Ideas` with `V`, types `\m`, then `Kitchen/Later` and Enter
- **THEN** a buffer for `pages/Kitchen___Later.md` holds both blocks with their children, and `pages/Recipes.md` keeps only `- Apple cake` and its children

#### Scenario: Complete the page name

- **WHEN** the user types `:Lsg move Fr` and presses Tab
- **THEN** the completion offers `Fruit`

### Requirement: Show page names in pickers and the quickfix list

When `picker_names` is on, its default, each row of a snacks.nvim picker whose file is a page or journal of a garden that a running `logseq_gardener` client serves SHALL show the page's title from `lsg.pageTitles` in place of the file's path, and keep the icon, line, column and text that snacks.nvim draws around it. A title wider than the row's room SHALL lose namespace parts from the front, shown as `…/`, and keep the page's own name whole. The preview of such a row SHALL be titled with the file's path relative to the working folder. Every other row SHALL look as snacks.nvim and the user's config make it.

The text that snacks.nvim matches what the user types against SHALL hold the title of such a row after the text the source gave the item, so typing the title the row shows, or part of it, keeps the row, and typing the file's path keeps it as before. With `picker_names` off, or for a row that shows a path, the matched text SHALL be the source's own.

When the user's config leaves `'quickfixtextfunc'` empty, the plugin SHALL set it, so each quickfix or location list entry in such a garden shows `title|line col N| text`, and every other entry keeps Neovim's own format.

`require("lsg").setup({ picker_names = false })`, and the `Snacks.toggle` with id `lsg_picker_names` on `<leader>uR` in a garden buffer, SHALL turn the names off, and the rows show paths. Without snacks.nvim, `<leader>uR` SHALL flip the setting and say so.

The title is the one Logseq 0.10.15 shows for the page in its Linked References ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L190-L245)). The row shows the title, so the title is what a reader types: a row matches by the title it shows, and in another letter case as snacks.nvim's smart case decides. For the page cases of `.claude/rules/logseq-parity.md`: a page with a file shows its title; an alias, a page that only links, tags or property values name, and a namespace parent with no file have no file, so no row points to them; a journal with a file shows its title in the graph's format, and one without a file has no row; a page written in another letter case shows its file's title; a page with `public:: false` is still a page in the app and shows its title; a file in a folder that `:hidden` in `logseq/config.edn` names is no page in Logseq, so its row keeps its path; the pages Logseq creates in every graph and for property keys have no file unless the graph writes one.

#### Scenario: References list pages by name

- **WHEN** LazyVim opens `pages/Recipes.md` of the fixture garden, with `pages/lemon-notes.md` titled `Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market` linking `[[Fruit/Apple]]`, and the user presses `gr` on `[[Fruit/Apple]]`
- **THEN** the rows start with `Recipes:`, `Fruit:`, `Jan 2nd, 2026:` and `Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market:`, and no row shows `.md`

#### Scenario: A narrow row keeps the page's own name

- **WHEN** the row for `pages/lemon-notes.md` has less room than its title
- **THEN** it starts with `…/Notes on Lemons and Limes From the Market`

#### Scenario: The preview shows the path

- **WHEN** the first row is selected
- **THEN** the preview's title is the row's file path, such as `journals/2026_01_02.md`

#### Scenario: Type a title that differs from the file name

- **WHEN** `gr` on `[[Fruit/Apple]]` lists `pages/lemon-notes.md`, titled `Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market`, and the user types `'Fruit/Citrus`
- **THEN** that row is the only one left

#### Scenario: Type a journal's title

- **WHEN** the same picker lists `journals/2026_01_02.md` and the user types `'Jan 2nd`
- **THEN** the journal's row, `Jan 2nd, 2026`, is the only one left

#### Scenario: Type the path

- **WHEN** the user types `'lemon-notes`
- **THEN** the row for `pages/lemon-notes.md` is the only one left

#### Scenario: A file outside the garden keeps its path

- **WHEN** a picker lists a Markdown file in the folder above the garden
- **THEN** its row shows the file's path

#### Scenario: The quickfix list shows page names

- **WHEN** the quickfix list holds an entry at line 1, column 3 of `pages/Fruit___Apple.md`, one at line 4 of `journals/2026_01_02.md` and one in a file outside the garden
- **THEN** the quickfix window shows `Fruit/Apple|1 col 3| An apple`, `Jan 2nd, 2026|4| TODO buy more` and the third entry's path

#### Scenario: With the names off, a title matches no row

- **WHEN** the user turns the names off with `<leader>uR`, presses `gr` on `[[Fruit/Apple]]` and types `'Jan 2nd`
- **THEN** no row is left

#### Scenario: Turn the names off

- **WHEN** the user presses `<leader>uR` in a garden buffer and then `gr`
- **THEN** the rows show file paths, and a second `<leader>uR` shows names again

### Requirement: List the tasks scheduled or due in the coming days

`:Lsg scheduled` SHALL run `lsg.scheduledDeadlines` and put its items in the quickfix list, titled `Scheduled and deadline`, each at its block's first line with the item's text, and open the quickfix window. With no item, it SHALL say `Nothing scheduled or due in the coming days` and leave the quickfix list as it was. The default key `<localleader>js`, with the which-key description `Scheduled and deadline`, SHALL run the subcommand in normal mode, and `keys.scheduled = false` SHALL leave it unset. A server without the command SHALL get the plugin's message that `lsg` is too old.

#### Scenario: List the week's tasks

- **WHEN** a person presses `\js` in a garden with a task scheduled tomorrow
- **THEN** the quickfix window opens with the task, and `<CR>` on it opens the task's page at the task

#### Scenario: Nothing to list

- **WHEN** a person runs `:Lsg scheduled` in a garden with no open task dated in the coming days
- **THEN** the plugin says `Nothing scheduled or due in the coming days`

### Requirement: List the NOW and NEXT tasks

`:Lsg now` SHALL run `lsg.nowAndNext` and put its items in the quickfix list, titled `Today's queries`, each at its place with the item's text, and an item without a place as a line of text only, then open the quickfix window. With no item, it SHALL say `Today's queries found nothing` and leave the quickfix list as it was. The default key `<localleader>jn`, with the which-key description `Today's queries (NOW, NEXT)`, SHALL run the subcommand in normal mode, and `keys.now_next = false` SHALL leave it unset. With a server that lacks the command, the plugin SHALL say that `lsg` is too old.

#### Scenario: List the tasks

- **WHEN** a person presses `\jn` in a garden whose config holds Logseq's template queries and whose journal of today holds `- NOW Draft`
- **THEN** the quickfix window opens with `🔨 NOW: NOW Draft`, and `<CR>` on it opens today's journal at the task

#### Scenario: Nothing to list

- **WHEN** a person runs `:Lsg now` in a garden whose default queries match nothing
- **THEN** the plugin says `Today's queries found nothing`

### Requirement: List a block's references from its code lens

The plugin SHALL answer the lens command `lsg.blockReferences` by running the command on the server and putting the locations in the quickfix list titled `References`, then opening the list, as a click on Logseq's count lists the references below the block. LazyVim's `<leader>cc` runs the lens on the cursor's line. `lsg_codelens` and the `codelens` option SHALL switch these counts as they switch the page counts on namespace pages. `mise run lsp:nvim-check` SHALL check that running the lens on a referenced block of the fixture garden fills the quickfix list.

#### Scenario: Run the lens on a referenced block

- **WHEN** the cursor is on the bullet line of a block of the fixture garden that one block references and `vim.lsp.codelens.run()` runs
- **THEN** the quickfix list is titled `References` and holds the location of that reference

### Requirement: Start LazyVim in a Logseq garden on a garden start screen

When Neovim starts with no file and its working folder is at or below a folder that holds `logseq/config.edn`, the plugin SHALL add a section to snacks.nvim's dashboard, after the header and before the dashboard's own keys. The section's title SHALL name the garden's folder. It SHALL hold these items:

- `t`, Today's journal, which opens today's journal as `:Lsg journal` does;
- `a`, All pages, which starts `:Lsg page ` on the command line, where completion lists the garden's page names, named after Logseq's All pages;
- `F`, Review flashcards, which runs `:Lsg cards`;
- `b`, The LazyVim Logseq book, which runs `:Lsg tutorial`;
- up to five of the garden's files under `pages/` and `journals/` from Neovim's recent files, newest first, each named by its page name or its journal's file name, with snacks.nvim's automatic number keys.

The plugin's `lazy.lua` SHALL add the section through an optional spec for snacks.nvim, so a lazy.nvim install needs no extra lines. A dashboard key SHALL start `lsg lsp` for the garden when no client runs for it, without attaching it to the dashboard, and the first page of the garden that opens SHALL reuse that client. Outside a garden the dashboard SHALL be the one LazyVim draws.

`start_screen` in `require("lsg").setup()` SHALL choose the start screen: `"dashboard"`, the default, adds the section; `"journal"` opens today's journal once the garden's server is ready, and until then the section shows only that the journal is opening, as Logseq 0.10.15 opens a graph on its Journals view with today's journal first; `false` leaves the dashboard as LazyVim draws it.

This requirement opens pages and decides nothing about which pages `lsg` knows, so the Logseq parity cases do not apply.

#### Scenario: The dashboard in a garden

- **WHEN** LazyVim starts with no file in a garden's folder
- **THEN** no key of the section is a key of LazyVim's dashboard or one of Vim's motions `h`, `j`, `k` and `l`, and the dashboard shows the garden's name and the items Today's journal on `t`, All pages on `a`, Review flashcards on `F` and The LazyVim Logseq book on `b`, above LazyVim's own keys

#### Scenario: Today's journal from the dashboard

- **WHEN** the reader presses `t` on the dashboard in a garden
- **THEN** a `logseq_gardener` client starts with the garden as its root and today's journal opens with that client attached

#### Scenario: All pages from the dashboard

- **WHEN** the reader presses `a` on the dashboard in a garden with no `lsg lsp` running, types `Recipes` and presses Enter
- **THEN** a `logseq_gardener` client starts with the garden as its root and `pages/Recipes.md` opens

#### Scenario: Recent pages of the garden

- **WHEN** Neovim's recent files hold a page and a journal of the garden, a file outside it and a file in the garden's `logseq/` folder, and LazyVim starts in the garden's folder
- **THEN** the section lists the page and the journal, and `1` opens the newer of them

#### Scenario: The dashboard outside a garden

- **WHEN** LazyVim starts with no file in a folder outside any garden
- **THEN** the dashboard shows LazyVim's header and keys, and no garden section

#### Scenario: Open today's journal at start

- **WHEN** `start_screen = "journal"` and LazyVim starts with no file in a garden's folder
- **THEN** today's journal opens as soon as the garden's server is ready, and the dashboard's section shows only Opening today's journal… until then

#### Scenario: Turn the section off

- **WHEN** `start_screen = false` and LazyVim starts with no file in a garden's folder
- **THEN** the dashboard shows no garden section

### Requirement: Edit journals in the Journals view

The Journals view that `<localleader>ja` and `:Lsg journals` open SHALL be a buffer the person edits, as Logseq 0.10.15 edits each journal's blocks in its Journals view ([`journal.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L26-L93)). Each journal's lines, between its `# ` title and its linked references, SHALL be that journal's text. `:w` SHALL save each journal whose lines changed to the journal's file, through the file's buffer, and SHALL create the file of a journal that had none. A journal whose lines did not change SHALL keep its file untouched, and a journal with no file whose only line is still `-` SHALL get no file. When `lsg lsp` sends a `template` for today's journal, the view SHALL show the template's text as today's lines in place of `-`, as Logseq 0.10.15's Journals view shows today's journal with the default journal template ([`create-today-journal!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L823-L850)), and `:w` SHALL save today's journal with those lines and any edits to them, even when they did not change. When the person deletes every line of the template from a journal with no file, `:w` SHALL write no file.

The titles, the linked references and the empty lines between journals SHALL stay as the view drew them. When an edit changed one of them, `:w` SHALL write no file and SHALL name the first changed line. When a journal's file or open buffer changed after the view drew it, `:w` SHALL write no file and SHALL name the journal. After a save, the view SHALL draw again from the files. While the view holds changes that are not saved, coming back to it SHALL keep them, and more journals SHALL load only after a save.

`lsg lsp` SHALL attach to the view, so completion, `K`, `gd` and `gr` work in it as in a page, and the view's text SHALL add no page, link or reference to the graph. `<CR>` SHALL open the journal or the referencing page at the line under the cursor. The view SHALL leave `gd` to LazyVim, so `gd` follows the link under the cursor.

This requirement keeps the journals the view shows, which the existing journal requirements decide, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Write a block under today's journal

- **WHEN** the person adds a line under today's title in the view and runs `:w`
- **THEN** today's journal file holds the new line, the other journals' files are unchanged, and the view is no longer modified

#### Scenario: A journal with no file gets one

- **WHEN** the view shows a journal with no file as `-`, and the person types `- Met Ana` in its place and runs `:w`
- **THEN** the journal's file is created in the journals folder with `- Met Ana`

#### Scenario: An edit to a linked reference is refused

- **WHEN** the person changes a line under `## 1 Linked Reference` and runs `:w`
- **THEN** no file is written, the message names that line, and the view stays modified

#### Scenario: A journal changed elsewhere is refused

- **WHEN** the person edits a journal in the view, then changes the same journal in its own buffer, comes back and runs `:w` in the view
- **THEN** no file is written and the message names the journal

#### Scenario: Completion in the view

- **WHEN** the person types `[[` in a journal's lines in the view
- **THEN** `lsg lsp` offers page names, and no page of the graph gains a reference from the view's text

#### Scenario: Follow a link in the view

- **WHEN** the person presses `K` and then `gd` on `[[Fruit/Pear]]` in a journal's lines in the view
- **THEN** `K` shows the page's hover, as in a page, and `gd` opens `pages/Fruit___Pear.md`, and `<CR>` on the same line still opens the journal at that line

#### Scenario: Today's journal shows its template

- **GIVEN** `logseq/config.edn` sets `:default-templates {:journals "Daily"}`, the `Daily` template writes `- Notes`, and today's journal has no file
- **WHEN** `\ja` opens the Journals view and the person runs `:w` without an edit
- **THEN** the view shows `- Notes` under today's title, and today's journal file is created holding `- Notes`

#### Scenario: Edit today's template before saving

- **GIVEN** the view shows today's template `- Notes`
- **WHEN** the person adds `  - Met Ana` under it and runs `:w`
- **THEN** today's journal file holds `- Notes` and `  - Met Ana`

### Requirement: List the pages linked to and from the page

`:Lsg graph` and its key, `\g` by default, SHALL offer, with `vim.ui.select` and the page's title as the prompt, the pages that `lsg.pageGraph` answers for the current page, each marked `→` when the page links to it or tags it, `←` when it links to the page, `↔` both ways, followed by `(tag)` for one of the page's tags and `(no file)` for a page that has no file yet. `:Lsg graph journals` and its key, `\G` by default, SHALL do the same with the journals that link to the page, as Logseq's Show Journals switch adds them. Picking a page with a file SHALL open it, and picking a page without a file SHALL open it as `:Lsg page` does. A page with no linked pages SHALL say `No pages link to or from this page`.

#### Scenario: Follow a page the page links to

- **WHEN** `\g` is pressed in `pages/Apple.md`, which links to `Fruit`, and `→ Fruit` is picked
- **THEN** `pages/Fruit.md` opens

#### Scenario: Add the journals

- **WHEN** `journals/2026_12_01.md` links to `Apple` and `\G` is pressed in `pages/Apple.md`
- **THEN** the picker offers `← Dec 1st, 2026`, which `\g` leaves out

#### Scenario: Nothing linked

- **WHEN** `\g` is pressed in a page that links to nothing and that nothing links to
- **THEN** the command says `No pages link to or from this page`

### Requirement: List the favorites and add or remove this page

`:Lsg favorites` and its key, `\F` by default, SHALL offer, with `vim.ui.select` and the prompt `Favorites`, a first row that reads `☆ Add <page> to favorites`, or `★ Remove <page> from favorites` when the page is a favorite, followed by the favorites that `lsg.favorites` answers, each by its name, with `(no file)` for a page that has no file yet. Picking the first row SHALL do what `:Lsg favorites toggle` does. Picking a page with a file SHALL open it, and picking a page without a file SHALL open it as `:Lsg page` does. With no favorites and no page, the command SHALL say so. `:Lsg favorites toggle`, and the `favorite_toggle` key, which has no key by default, SHALL run `lsg.toggleFavorite` for the page, save `logseq/config.edn` once the edit lands in its buffer, as Logseq saves the file, and say `Added <page> to favorites` or `Removed <page> from favorites`. While the buffer of `logseq/config.edn` has unsaved changes, the toggle SHALL refuse and ask for a save first, so the server's edit lands on the text it read.

#### Scenario: Add the page from the picker

- **WHEN** `logseq/config.edn` has no favorites and `\F` is pressed in `pages/Recipes.md` and the first row is picked
- **THEN** the picker offered only `☆ Add Recipes to favorites`, and `logseq/config.edn` is saved with `:favorites ["Recipes"]`

#### Scenario: Open a favorite

- **WHEN** `Recipes` is a favorite and `\F` is pressed in `pages/Fruit___Apple.md` and `Recipes` is picked
- **THEN** the picker offered `☆ Add Fruit/Apple to favorites` and `Recipes`, and `pages/Recipes.md` opens

#### Scenario: Take the page out without the picker

- **WHEN** `Recipes` is a favorite and `:Lsg favorites toggle` runs in `pages/Recipes.md`
- **THEN** `logseq/config.edn` is saved with `:favorites []`

### Requirement: Show a linked image in the page

In a Logseq graph buffer, the plugin SHALL ask snacks.nvim's image module to draw each image that a Markdown image link `![label](path)` names, under the link, as Logseq 0.10.15 shows the image in place of a link that starts with `!` ([`block.cljs` show-link?](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L989-L1011), [`image-link`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L432-L458)). It SHALL do so with no setup beyond the plugin's own, while the `images` option is true, which is the default. It SHALL draw nothing when `images` is false, when snacks.nvim is not installed, or when the reader's snacks.nvim config sets `image.enabled = false`; the link then stays text, and `gx` still opens the image.

A link to a file in the graph's `assets/` folder, written `../assets/name`, `./assets/name`, `/assets/name` or `assets/name`, SHALL find `name` in the `assets/` folder at the graph's root, as Logseq 0.10.15 joins such a link to the graph's folder ([`make-asset-url`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1456-L1476), [`local-asset?`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/config.cljs#L18-L21)). This holds in a page, in a journal and in the Journals view. Any other link, such as an `https://` URL, SHALL be left to snacks.nvim to find.

The image depends on the file the link names, not on which page holds the link, so the page cases that decide which pages `lsg` knows reduce to which buffer holds the link: a page with a file, a journal with a file and a new page buffer with no file each sit in the graph, and their links find `assets/` at the graph's root. A page that only a link, tag or property names, an alias, a namespace parent with no file, a journal with no file, a hidden page and the pages Logseq creates in every graph have no text of their own until a buffer opens them, and that buffer follows the same rule. The letter case of a page name plays no part.

#### Scenario: An image in a page

- **WHEN** `pages/Recipes.md` holds `- ![cake](../assets/cake.png)` and `assets/cake.png` exists, in a terminal that draws images
- **THEN** snacks.nvim draws `assets/cake.png` under the link in the page's window

#### Scenario: An image in the Journals view

- **WHEN** the 2026-12-28 journal holds `- ![cake](../assets/cake.png)` and `\ja` opens the Journals view
- **THEN** snacks.nvim draws the graph's `assets/cake.png` under the link in the view

#### Scenario: A link written without `../`

- **WHEN** a page holds `- ![cake](assets/cake.png)`
- **THEN** snacks.nvim draws the graph's `assets/cake.png`, as Logseq does

#### Scenario: Images turned off

- **WHEN** the reader calls `require("lsg").setup({ images = false })` and opens `pages/Recipes.md`
- **THEN** the plugin asks snacks.nvim to draw nothing, and the link shows as text

#### Scenario: Without snacks.nvim

- **WHEN** snacks.nvim is not installed and `pages/Recipes.md` holds an image link
- **THEN** the page opens with no error and the link shows as text

### Requirement: Report whether the terminal draws images

`:checkhealth lsg` SHALL say whether snacks.nvim is installed and whether the terminal draws images, as snacks.nvim detects it. When the terminal can't, it SHALL say that image links stay text and that `gx` opens the image, and point to `:checkhealth snacks` for the terminals snacks.nvim supports.

#### Scenario: A terminal that can't draw images

- **WHEN** `:checkhealth lsg` runs in a terminal that snacks.nvim finds no image support in
- **THEN** the report warns that image links show as text and suggests `gx` and `:checkhealth snacks`

### Requirement: Show a block reference as its block's text

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL hide each block reference `((uuid))` that has the server's inlay hint right after it, together with one space or tab before the reference, using `conceal` extmarks, so the line shows the block's first line where the reference is written. When no space or tab comes before the reference, the plugin SHALL hide the reference alone and draw the hint with no padding before it. The plugin SHALL hide nothing inside `{{embed …}}`, and nothing for a reference that has no hint, such as a reference to a block no file holds. While inlay hints are off for the buffer, the plugin SHALL hide no reference. The buffer's text SHALL be unchanged, and Neovim SHALL show the reference as written on the cursor's line.

Logseq 0.10.15 draws a block reference as the referenced block's content ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L877-L885)), shows the raw text of a block while you edit it, and shows the id of a reference to a block it can't find with a warning ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L942-L945)). A block reference makes no page and the requirement decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A reference off the cursor's line

- **WHEN** LazyVim at 60 columns shows the line `- Kept ((66f1a2b0-0000-4000-8000-000000000002)) and some more words to wrap here.` of the fixture garden, with the cursor on another line
- **THEN** the screen shows `- Kept Store apart from` and no part of the uuid on that line

#### Scenario: A reference on the cursor's line

- **WHEN** the cursor moves onto that line
- **THEN** the screen shows `((66f1a2b0-0000-4000-8000-000000000002)) Store apart from`

#### Scenario: Inlay hints off

- **WHEN** inlay hints are turned off for the buffer with `vim.lsp.inlay_hint.enable(false, { bufnr = 0 })` and the cursor is on another line
- **THEN** the screen shows `((66f1a2b0-0000-4000-8000-000000000002))` on that line

#### Scenario: A broken reference

- **WHEN** a line holds `((66f1a2b0-0000-4000-8000-00000000dead))`, an id no block has, and the cursor is on another line
- **THEN** the screen shows the id on that line

#### Scenario: Where the hidden and the hint go

- **WHEN** `require("lsg.hints").place` gets a hint at the end of `see ((66f1a2b0-0000-4000-8000-000000000002))` and a hint at the end of `x,((66f1a2b0-0000-4000-8000-000000000002))`
- **THEN** it returns the first hint with padding before it and a range to hide that starts at the space after `see`, and the second hint with no padding before it and a range to hide that starts at `((`

### Requirement: Search the text of every block in a picker

`:Lsg blocks [words]` SHALL open a snacks.nvim picker titled `Search blocks` that runs `lsg.searchBlocks` with the typed text and the current buffer's document each time the text changes, starting with `words` typed when they are given. Each row SHALL show the block's text on one line, with each typed word highlighted, then its page and the first line of each block above it in parentheses, joined by ` › `, each parent cut to 32 characters. The picker SHALL preview the block's file, and Enter SHALL open the page at the block's first line with its folds open. When snacks.nvim is not installed, the command SHALL ask for the words with `vim.ui.input` when none are given and offer the blocks with `vim.ui.select`, and choosing one SHALL open it the same way. When the server lacks `lsg.searchBlocks`, the command SHALL say to update `lsg`. `:Lsg <Tab>` SHALL list `blocks`.

When the client attaches, the plugin SHALL map `<localleader>k` in normal mode to `:Lsg blocks`, with the which-key description `Search all blocks`, under the action name `blocks` of the option `keys`. The key's mnemonic: Logseq opens its search box with `mod+k`. `<localleader>k` SHALL be a key that neither LazyVim nor its extras map.

#### Scenario: Find a child block from another page

- **WHEN** LazyVim opens `pages/Fruit.md` of the fixture garden, the user types `\k` and then `cellar four`
- **THEN** the picker shows `Peel four [[Malus]] from the cellar.  (Recipes › Apple cake #[[multi word]] #swe…)` with `four` and `cellar` highlighted, and Enter opens `pages/Recipes.md` with the cursor on that block

#### Scenario: Without snacks.nvim

- **WHEN** Neovim without snacks.nvim runs `:Lsg blocks serves 8` on the fixture garden
- **THEN** `vim.ui.select` offers `Apple cake #[[multi word]] #sweet type:: recipe serves:: 8  (Recipes)`

### Requirement: Show a linked image at its saved size

In a Logseq graph buffer, when snacks.nvim draws an image whose link is followed by a map with `:width`, such as `![photo](../assets/photo.png){:height 331, :width 397}`, the plugin SHALL ask snacks.nvim to draw the image that many pixels wide, as Logseq 0.10.15 sets the image's width from the saved `:width` ([`resizable-image`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L265-L300)). It SHALL turn the width into terminal columns the way snacks.nvim turns an image's own width into columns, so an image saved at half its own width shows at half the width snacks.nvim gives the image without a saved size. The image SHALL keep its proportions, and SHALL fit in the window. The saved width SHALL take the place of snacks.nvim's `doc.max_width` for that image. An image without a saved width SHALL show as snacks.nvim draws it now, and an image whose saved size is taken away SHALL go back to that size.

The saved size belongs to the link, not to a page, so the page cases that decide which pages `lsg` knows reduce to which buffer holds the link, as for [Show a linked image in the page](#requirement-show-a-linked-image-in-the-page). The Journals view follows the same rule.

#### Scenario: An image with a saved width

- **WHEN** `pages/Recipes.md` holds `- ![cake](../assets/cake.png){:height 200, :width 400}`, in a terminal that draws images
- **THEN** snacks.nvim draws `assets/cake.png` 400 pixels wide, in columns as snacks.nvim counts them

#### Scenario: A saved width wider than the window

- **WHEN** the saved width needs more columns than the window has
- **THEN** the image fits in the window's width

#### Scenario: A link with no saved size

- **WHEN** the link is `- ![cake](../assets/cake.png)`
- **THEN** snacks.nvim draws the image as its own settings allow

### Requirement: Resize the image under the cursor

In a Logseq graph buffer, `\+` SHALL make the image under the cursor a quarter wider, `\-` SHALL divide its width by the same 1.25, so `\-` after `\+` gives back the size, and `\=` SHALL take its saved size away. A count SHALL repeat `\+` and `\-`. The keys stand for Vim's `CTRL-W +`, `CTRL-W -` and `CTRL-W =`, which resize windows. `:Lsg resize +`, `:Lsg resize -` and `:Lsg resize =` SHALL do the same, and `:Lsg resize 400` SHALL make the image 400 pixels wide. Each SHALL keep the image's proportions and write the size through `lsg.resizeImage`, so the line holds `{:height H, :width W}` as Logseq writes it after a drag. Logseq has no key for this; a drag on the image's edge is its only way.

The image under the cursor SHALL be the image link the cursor is on, or else the first image link on the cursor's line. The size to grow or shrink from SHALL be the saved size when the link has one, and otherwise the size snacks.nvim draws the image at, in the same pixels. When the link has no saved size and snacks.nvim hasn't drawn the image, such as in a terminal that can't draw images, the plugin SHALL write nothing and say why. A line with no image link SHALL get a message that says so.

`\+` SHALL not grow an image past the width snacks.nvim can draw it at, its own size, and SHALL say so when the image is already that wide. The keys work in a buffer of a page or journal file. The Journals view's buffer has no file of its own, so there the plugin SHALL say to open the journal to resize the image.

#### Scenario: Grow an image with no saved size

- **WHEN** snacks.nvim draws `![cake](../assets/cake.png)` 40 columns wide in a terminal whose columns are 10 pixels wide at a scale of 1, and the cursor is on the link
- **AND** the reader presses `\+`
- **THEN** the line becomes `![cake](../assets/cake.png){:height H, :width 500}`, with `H` the drawn height in the same pixels times 1.25

#### Scenario: Shrink an image with a saved size

- **WHEN** the line is `![cake](../assets/cake.png){:height 400, :width 500}` and the reader presses `\-`
- **THEN** the line becomes `![cake](../assets/cake.png){:height 320, :width 400}`

#### Scenario: Set a width

- **WHEN** the line is `![cake](../assets/cake.png){:height 400, :width 500}` and the reader runs `:Lsg resize 250`
- **THEN** the line becomes `![cake](../assets/cake.png){:height 200, :width 250}`

#### Scenario: Back to the image's own size

- **WHEN** the line is `![cake](../assets/cake.png){:height 400, :width 500}` and the reader presses `\=`
- **THEN** the line becomes `![cake](../assets/cake.png)`

#### Scenario: An image that isn't drawn

- **WHEN** the terminal can't draw images, the line is `![cake](../assets/cake.png)` and the reader presses `\+`
- **THEN** the line stays the same and a message says the image's size is unknown until snacks.nvim draws it

### Requirement: Show the server's messages

The plugin SHALL show each `window/showMessage` notification from `lsg lsp` with `vim.notify`, at the level of its type: an error as `ERROR`, a warning as `WARN`, information as `INFO` and a log message as `DEBUG`, titled `lsg`. It SHALL do so through the client's own handler, so a message reaches the person when another plugin replaces Neovim's global handler. noice.nvim, which LazyVim turns on, sets that handler to a function it never defines, and Neovim then drops every message, such as the values `gr` shows for a Datalog query that counts.

#### Scenario: Values from gr

- **WHEN** a person presses `gr` on a `#+BEGIN_QUERY` block whose query is `[:find (count ?b) :where [?b :block/marker "TODO"]]` in LazyVim, and the garden holds three TODO blocks
- **THEN** a notification titled `lsg` shows `The query found:` and `3`

#### Scenario: Another plugin replaced the global handler

- **WHEN** `vim.lsp.handlers["window/showMessage"]` is `nil` and the server sends an information message
- **THEN** `vim.notify` gets the message at the `INFO` level

### Requirement: Run one lsg lsp for each garden

A Neovim SHALL run at most one `logseq_gardener` client for each garden. The plugin SHALL give each client the garden's folder as its root with symbolic links resolved, both when `vim.lsp.enable` starts the client for a page and when the garden start screen starts it, so two paths to one garden name one root and Neovim reuses the running client. A client that `:lsp restart` replaces SHALL leave no `lsg lsp` process running. `:checkhealth lsg` SHALL warn when two `logseq_gardener` clients serve one garden, naming the garden and the clients' ids, and its advice SHALL give a command that stops the newer client by its id.

A worktree and the checkout it came from are two gardens, each with its own files, so each SHALL have its own client.

#### Scenario: Two paths to one garden

- **WHEN** Neovim opens `pages/Recipes.md` in a garden, then opens `pages/Fruit.md` through a symbolic link to the same garden folder
- **THEN** one `logseq_gardener` client runs, and both buffers are attached to it

#### Scenario: The garden start screen names the garden through a link

- **WHEN** a page of a garden is open and the garden start screen asks for the client of that garden through a symbolic link to its folder
- **THEN** the start screen gets the running client, and no second client starts

#### Scenario: Restart the client

- **WHEN** a page of a garden is open and `:lsp restart` runs
- **THEN** one `logseq_gardener` client runs for the garden, and one `lsg lsp` process runs under Neovim

#### Scenario: Change the garden's settings

- **WHEN** a page of a garden is open and `logseq/config.edn` changes on disk
- **THEN** the running client reads the new settings, and no second client starts

#### Scenario: A worktree and its checkout

- **WHEN** Neovim opens a page of a garden and a page of a copy of that garden in another folder, as a Git worktree is
- **THEN** two `logseq_gardener` clients run, one for each folder

#### Scenario: Two clients serve one garden

- **WHEN** two `logseq_gardener` clients run with roots that resolve to one folder, and `:checkhealth lsg` runs
- **THEN** the report warns that the garden has two `lsg lsp` clients, naming the folder and both clients' ids
- **AND** its advice gives a command that stops the newer client by its id, leaving the older one running

### Requirement: Every keymap description starts with Logseq

Every keymap the plugin sets SHALL have a description that starts with `Logseq` and a space, as LazyVim starts the descriptions of a plugin's keymaps with the plugin's name. This SHALL hold for the keys in a Logseq graph buffer, the fold keys, the outline keys, the display switches, and the keys of the Journals view, the query results buffer and the flashcard review window. Where this spec gives a key's description, such as `Today's journal` for `<localleader>jj`, the key's description SHALL be that text after `Logseq `, so `<localleader>jj` is described as `Logseq Today's journal`. A description SHALL name Logseq only once, so `]r` is `Logseq Next link` and `<leader>uH` is `Logseq Toggle Highlights`. Typing `logseq` in LazyVim's keymap picker, `<leader>sk`, SHALL then list every keymap the plugin sets. In a LazyVim whose plugins sit under Neovim's data folder, as lazy.nvim installs them, it SHALL list no keymap from LazyVim or its plugins.

#### Scenario: A key in a Logseq graph buffer

- **WHEN** the `logseq_gardener` client attaches to a buffer with the default options
- **THEN** `<localleader>jj` is described as `Logseq Today's journal`, `]r` as `Logseq Next link`, and `zc` as `Logseq Close fold (writes collapsed::)`

#### Scenario: Every buffer-local keymap the plugin sets

- **WHEN** the `logseq_gardener` client attaches to a buffer with the default options
- **THEN** every buffer-local keymap in that buffer, in Normal, Insert, Visual, Select and Operator-pending mode, has a description that starts with `Logseq `, except the keymaps Neovim's own runtime sets, such as the Markdown ftplugin's `[[` and the `K` Neovim maps for hover

#### Scenario: A display switch

- **WHEN** snacks.nvim is installed and the client attaches to a buffer
- **THEN** `<leader>uW` is described as `Logseq Toggle Space Between Blocks`, and without snacks.nvim it has the same description

#### Scenario: Finding the keymaps in LazyVim

- **WHEN** a person in a LazyVim whose plugins sit under Neovim's data folder opens a Logseq graph page, presses `<leader>sk` and types `logseq`
- **THEN** the picker lists each keymap the plugin set in that buffer, and none of LazyVim's

### Requirement: Start the client again after the shared server ends

When a `logseq_gardener` client exits with a non-zero status that no `:lsp stop`, `:lsp restart` or Neovim exit asked for, the plugin SHALL start the client again for the garden's open buffers. It SHALL do so at most once a minute for a garden; after a second exit within that minute it SHALL leave the buffers without a client.

#### Scenario: The shared server ends

- **WHEN** a page of the fixture garden is open and the shared server's process is ended
- **THEN** a new `logseq_gardener` client attaches to the page's buffer, and `lsg/status` answers from a new server

#### Scenario: The server ends twice in a minute

- **WHEN** the shared server is ended, the client starts again, and the new server is ended within a minute
- **THEN** the page's buffer has no `logseq_gardener` client

### Requirement: Show a query's results inside an embed

An embed SHALL show the results of each `{{query …}}` macro and `#+BEGIN_QUERY` block in the embedded block or page under the query's last line, run as the query's own block on the embedded page, as Logseq 0.10.15 draws them. In [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1475) `macro-cp` calls `macro-query-cp` with no check for `:embed?`, and `block-embed` and `page-embed` render the embedded blocks with their own `:block`, which [`custom-query`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L150) takes as the query's block. The results SHALL show the lines the query shows on its own page, and SHALL follow the switch that shows query results.

The page cases of the Logseq parity rule do not apply: this requirement decides which block a query runs as, and the pages a query matches follow the query requirements in `garden-queries` and `garden-advanced-queries`.

#### Scenario: A page embed shows its query's results

- **WHEN** `pages/A.md` holds `- {{query (task TODO)}}` and `- TODO write`, and `pages/B.md` holds `- {{embed [[A]]}}`
- **THEN** the embed on `B` shows the query's line, then `Live query · 1 result` and `TODO write` under it, then `A`'s `TODO write` block

#### Scenario: The query runs as its block on the embedded page

- **WHEN** a `#+BEGIN_QUERY` with `:inputs [:parent-block]` that lists its parent's children sits under `Parent` on page `A`, and page `B` embeds `A` and, under a block of its own, embeds `Parent` by its id
- **THEN** both embeds show the query's results as the children of `A`'s `Parent`, not of a block on `B`

#### Scenario: The query switch hides the results

- **WHEN** the switch that shows query results is off
- **THEN** an embed shows each embedded query's lines as the page writes them, with no results

### Requirement: Edit a page's linked references in a split

`<localleader>L` and `:Lsg linked` SHALL open the current page's linked references in a split below the page, as Logseq 0.10.15 lists a page's linked references below it, grouped by page, each block under its parent blocks and with its children, and edits each block in place ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L189-L245)). The key SHALL be buffer-local, with a which-key name. When a window already shows the page's view, the key SHALL move to that window instead of opening another. `gr` SHALL stay LazyVim's references picker.

The view SHALL start with a title line that gives the page's title and the number of blocks that name it, such as `# Apple · 3 Linked References`. Each block SHALL show under a `## ` line with its page's title and its nearest parent blocks, then its lines and all its children's lines as its page holds them, less the block's own indentation. The blocks SHALL come in the order `lsg.linkedReferences` gives. A page with no linked references SHALL open no split and SHALL say so.

`:w` in the view SHALL save each block whose lines changed to its own page, its indentation put back, as `\qe` saves a query's results. `:w` SHALL save nothing and say why when a title line changed, when a page changed after the view showed it, or when a page holds unsaved edits. After a save, the view SHALL ask again and show the blocks that name the page now. `<CR>` SHALL open the page of the line under the cursor at that line.

Which pages count as linked references is decided by `lsg.linkedReferences` in the `language-server` capability; this requirement only shows them.

#### Scenario: Open a page's linked references

- **WHEN** the person presses `\L` on a page that a journal block and a nested block of another page link, the nested block with a child
- **THEN** a split opens below the page with the title line, the journal's block, then the other block under its page and parent with its child, and the page stays in its window

#### Scenario: Save an edited block

- **WHEN** the person changes a block's line and adds a child to it in the view, then runs `:w`
- **THEN** the block's own page holds the changed line and the new child at the block's indentation, and the view is no longer modified

#### Scenario: A block that no longer links the page leaves

- **WHEN** the person removes the link from a block in the view and runs `:w`
- **THEN** the block's page is saved, and the view shows one fewer linked reference

#### Scenario: A changed title is refused

- **WHEN** the person changes a `## ` line in the view and runs `:w`
- **THEN** no file is written, the message names the line, and the view stays modified

#### Scenario: The key again goes to the open view

- **WHEN** the view is open in a split and the person presses `\L` again in the page's window
- **THEN** the cursor moves to the view's window and no new window opens

### Requirement: Answer the live view's undo request

The plugin SHALL answer `lsg lsp`'s `lsg/undo` request by running `:undo`, or `:redo` when the request sets `redo`, in the buffer of the request's URI, whether or not a window shows it. It SHALL answer `{ applied = true }` when the buffer changed and `{ applied = false }` when it did not, such as when there is nothing to undo or the buffer is not loaded. The change reaches `lsg lsp` as the buffer's next change, as any edit does.

#### Scenario: Undo a change

- **WHEN** the buffer's last change replaced `- first` with `- first!` and the plugin receives `lsg/undo` for the buffer
- **THEN** the buffer holds `- first` again and the plugin answers `applied = true`

#### Scenario: Redo it

- **WHEN** the plugin then receives `lsg/undo` with `redo = true`
- **THEN** the buffer holds `- first!` and the plugin answers `applied = true`

#### Scenario: Nothing to undo

- **WHEN** the buffer has no change to undo and the plugin receives `lsg/undo`
- **THEN** the buffer is unchanged and the plugin answers `applied = false`

### Requirement: Delete the page in the buffer

`:Lsg delete` and its key, `\D` by default, SHALL ask with `vim.ui.select` and Logseq's prompt, `Are you sure you want to delete this page and its file?`, with the rows `Yes` and `Cancel`, Yes first, as Logseq's dialog focuses Yes ([`page_menu.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L31-L53)). On Yes it SHALL run `lsg.deletePage` on the buffer's page, save `logseq/config.edn` when the page left the favorites, open the home page that `\~` opens in each window that showed the buffer, as Logseq goes home, delete the buffer, and say `Deleted <page>`. Cancel, or no choice, SHALL change nothing. While the buffer has unsaved changes, or `logseq/config.edn`'s buffer has unsaved changes, the command SHALL refuse and ask for a save first, as Vim's `:bdelete` refuses a changed buffer, and SHALL not ask.

#### Scenario: Delete a page

- **WHEN** `\D` is pressed in `pages/Recipes.md` and `Yes` is picked
- **THEN** the prompt was Logseq's question, `pages/Recipes.md` is gone, `logseq/.recycle/pages_Recipes.md` holds its text, and no buffer holds `pages/Recipes.md`

#### Scenario: Cancel

- **WHEN** `:Lsg delete` runs in `pages/Recipes.md` and `Cancel` is picked
- **THEN** `pages/Recipes.md` and its buffer stay

#### Scenario: Unsaved changes

- **WHEN** `pages/Recipes.md` has unsaved changes and `\D` is pressed
- **THEN** nothing is asked, the file stays, and the plugin asks for a save first
