## ADDED Requirements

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

## MODIFIED Requirements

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
| `<localleader>yr` | normal | `:Lsg ref` |
| `<localleader>ye` | normal | `:Lsg embed` |
| `<localleader>yl` | normal | copies the link under the cursor as a reference |
| `<localleader>l` | normal | shows the menu of actions on the link under the cursor |
| `ir`, `ar` | operator-pending, visual | select the link under the cursor |
| `iO`, `aO` | operator-pending, visual | select the Logseq block under the cursor alone, or with its children |
| `<localleader>t` | normal, visual | `:Lsg task` |
| `<localleader>a`, `<localleader>b`, `<localleader>c` | normal, visual | `:Lsg priority A`, `B`, `C` |
| `<localleader>i` | normal | `:Lsg image` |
| `<localleader>v` | normal | `:Lsg preview` |

When which-key is installed, the plugin SHALL name the group at `<localleader>` `logseq` and the group at `<localleader>j` `journal` and the group at `<localleader>y` `copy` in that buffer. The description of `<localleader>t` SHALL name the task markers of both of Logseq's workflows, `TODO` or `LATER`, `DOING` or `NOW`, and `DONE`, so it is true whichever workflow `:preferred-workflow` sets and a search for "todo" or "task" in LazyVim's keymap picker finds the key. The option `keys` SHALL map each action name to a key, and `false` SHALL leave that key unset. A buffer without the client SHALL have none of these keys.

#### Scenario: Keys in a Logseq page

- **WHEN** the client attaches to `pages/Recipes.md` in LazyVim, whose `maplocalleader` is `\`
- **THEN** `\jj`, `\t`, `]j`, `\i` and `\v` are mapped in that buffer, with the descriptions `Today's journal`, `Next task state (TODO/LATER, DOING/NOW, DONE)`, `Next journal`, `Paste clipboard image` and `View page in browser`

#### Scenario: Change and remove keys

- **WHEN** `setup` runs with `keys = { journal_today = "<localleader>d", task = false }`
- **THEN** a Logseq graph buffer maps `\d` to today's journal, and leaves `\jj` and `\t` unmapped

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** Neovim opens a Markdown file outside a Logseq graph
- **THEN** `\jj` is unmapped in that buffer

### Requirement: Default keys meet no LazyVim key

With LazyVim's `mapleader`, Space, and LazyVim's `maplocalleader`, `\`, no key in the table of `Default keys in a Logseq graph buffer` SHALL equal a key that LazyVim or its `lang.markdown` extra maps in a Markdown buffer, start one, or extend one. The text objects `ir`, `ar`, `iO` and `aO` SHALL be the exception: they extend the `i` and `a` that LazyVim's mini.ai maps in operator-pending and visual mode, as every text object does. mini.ai defines no `r` or `O` text object, so these keys hide none of mini.ai's objects.

#### Scenario: The default keys

- **WHEN** LazyVim with the `lang.markdown` extra opens a Markdown file outside a Logseq graph
- **THEN** `mapcheck` returns nothing for each default key in normal mode, and for the task and priority keys in visual mode

#### Scenario: A new default lands on a LazyVim key

- **WHEN** a change makes `<leader>ca`, LazyVim's code action key, the default key of an action
- **THEN** `mise run nvim:lazyvim-check` fails and names the key

#### Scenario: The link text object beside mini.ai

- **WHEN** LazyVim opens a page of a Logseq graph holding `- See [[Fruit/Apple]] (soon)`, the user types `yir` with the cursor on `Fruit`, then `yi(` with the cursor on `soon`
- **THEN** `yir` copies `Fruit/Apple` and `yi(` copies `soon`

#### Scenario: The block text object beside mini.ai

- **WHEN** LazyVim opens a page of a Logseq graph holding `- Apple`, a child `- Pear` and `- Plum`, and the user types `daO` on `- Apple`
- **THEN** the page holds only `- Plum`
