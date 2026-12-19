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
| `<localleader>t` | normal, visual | `:Lsg task` |
| `<localleader>a`, `<localleader>b`, `<localleader>c` | normal, visual | `:Lsg priority A`, `B`, `C` |

When which-key is installed, the plugin SHALL name the group at `<localleader>` `logseq` and the group at `<localleader>j` `journal` and the group at `<localleader>y` `copy block` in that buffer. The description of `<localleader>t` SHALL name the task markers of both of Logseq's workflows, `TODO` or `LATER`, `DOING` or `NOW`, and `DONE`, so it is true whichever workflow `:preferred-workflow` sets and a search for "todo" or "task" in LazyVim's keymap picker finds the key. The option `keys` SHALL map each action name to a key, and `false` SHALL leave that key unset. A buffer without the client SHALL have none of these keys.

#### Scenario: Keys in a Logseq page

- **WHEN** the client attaches to `pages/Recipes.md` in LazyVim, whose `maplocalleader` is `\`
- **THEN** `\jj`, `\t` and `]j` are mapped in that buffer, with the descriptions `Today's journal`, `Next task state (TODO/LATER, DOING/NOW, DONE)` and `Next journal`

#### Scenario: Change and remove keys

- **WHEN** `setup` runs with `keys = { journal_today = "<localleader>d", task = false }`
- **THEN** a Logseq graph buffer maps `\d` to today's journal, and leaves `\jj` and `\t` unmapped

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** Neovim opens a Markdown file outside a Logseq graph
- **THEN** `\jj` is unmapped in that buffer

## ADDED Requirements

### Requirement: The LazyVim check finds the task key by "todo" and completes `/todo` and `/t`

In a Logseq page, `mise run nvim:lazyvim-check` SHALL check that LazyVim's keymap picker, which `<leader>sk` opens, lists the buffer's `\t` key for the search `todo` and for the search `task`. It SHALL also type `/todo`, and then `/t`, one character at a time on the empty bullet of a new page, and check each time that blink.cmp's menu lists `TODO` first and that accepting `TODO` leaves the line `- TODO `.

#### Scenario: Search the keymap picker for todo

- **WHEN** the check opens LazyVim's keymap picker in `pages/Recipes.md` with the search `todo`
- **THEN** the picker lists `\t`

#### Scenario: Complete /todo on a new page

- **WHEN** the check types `/todo` after the bullet of a new page and accepts the first item
- **THEN** the first item was `TODO` and the line reads `- TODO `

#### Scenario: Complete /t on a new page

- **WHEN** the check types `/t` after the bullet of a new page and accepts the first item
- **THEN** the first item was `TODO` and the line reads `- TODO `
