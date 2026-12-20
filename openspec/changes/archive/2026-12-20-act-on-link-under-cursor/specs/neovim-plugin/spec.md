## ADDED Requirements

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
| `<localleader>t` | normal, visual | `:Lsg task` |
| `<localleader>a`, `<localleader>b`, `<localleader>c` | normal, visual | `:Lsg priority A`, `B`, `C` |

When which-key is installed, the plugin SHALL name the group at `<localleader>` `logseq` and the group at `<localleader>j` `journal` and the group at `<localleader>y` `copy` in that buffer. The description of `<localleader>t` SHALL name the task markers of both of Logseq's workflows, `TODO` or `LATER`, `DOING` or `NOW`, and `DONE`, so it is true whichever workflow `:preferred-workflow` sets and a search for "todo" or "task" in LazyVim's keymap picker finds the key. The option `keys` SHALL map each action name to a key, and `false` SHALL leave that key unset. A buffer without the client SHALL have none of these keys.

#### Scenario: Keys in a Logseq page

- **WHEN** the client attaches to `pages/Recipes.md` in LazyVim, whose `maplocalleader` is `\`
- **THEN** `\jj`, `\t` and `]j` are mapped in that buffer, with the descriptions `Today's journal`, `Next task state (TODO/LATER, DOING/NOW, DONE)` and `Next journal`

#### Scenario: Change and remove keys

- **WHEN** `setup` runs with `keys = { journal_today = "<localleader>d", task = false }`
- **THEN** a Logseq graph buffer maps `\d` to today's journal, and leaves `\jj` and `\t` unmapped

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** Neovim opens a Markdown file outside a Logseq graph
- **THEN** `\jj` is unmapped in that buffer

### Requirement: Default keys meet no LazyVim key

With LazyVim's `mapleader`, Space, and LazyVim's `maplocalleader`, `\`, no key in the table of `Default keys in a Logseq graph buffer` SHALL equal a key that LazyVim or its `lang.markdown` extra maps in a Markdown buffer, start one, or extend one. The text objects `ir` and `ar` SHALL be the exception: they extend the `i` and `a` that LazyVim's mini.ai maps in operator-pending and visual mode, as every text object does. mini.ai defines no `r` text object, so `ir` and `ar` hide none of mini.ai's objects.

#### Scenario: The default keys

- **WHEN** LazyVim with the `lang.markdown` extra opens a Markdown file outside a Logseq graph
- **THEN** `mapcheck` returns nothing for each default key in normal mode, and for the task and priority keys in visual mode

#### Scenario: A new default lands on a LazyVim key

- **WHEN** a change makes `<leader>ca`, LazyVim's code action key, the default key of an action
- **THEN** `mise run nvim:lazyvim-check` fails and names the key

#### Scenario: The link text object beside mini.ai

- **WHEN** LazyVim opens a page of a Logseq graph holding `- See [[Fruit/Apple]] (soon)`, the user types `yir` with the cursor on `Fruit`, then `yi(` with the cursor on `soon`
- **THEN** `yir` copies `Fruit/Apple` and `yi(` copies `soon`
