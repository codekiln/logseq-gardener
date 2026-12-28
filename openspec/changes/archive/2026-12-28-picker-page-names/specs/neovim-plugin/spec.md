## ADDED Requirements

### Requirement: Show page names in pickers and the quickfix list

When `picker_names` is on, its default, each row of a snacks.nvim picker whose file is a page or journal of a garden that a running `logseq_gardener` client serves SHALL show the page's title from `lsg.pageTitles` in place of the file's path, and keep the icon, line, column and text that snacks.nvim draws around it. A title wider than the row's room SHALL lose namespace parts from the front, shown as `…/`, and keep the page's own name whole. The preview of such a row SHALL be titled with the file's path relative to the working folder. Every other row SHALL look as snacks.nvim and the user's config make it.

When the user's config leaves `'quickfixtextfunc'` empty, the plugin SHALL set it, so each quickfix or location list entry in such a garden shows `title|line col N| text`, and every other entry keeps Neovim's own format.

`require("lsg").setup({ picker_names = false })`, and the `Snacks.toggle` with id `lsg_picker_names` on `<leader>uR` in a garden buffer, SHALL turn the names off, and the rows show paths. Without snacks.nvim, `<leader>uR` SHALL flip the setting and say so.

The title is the one Logseq 0.10.15 shows for the page in its Linked References ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L190-L245)). For the page cases of `.claude/rules/logseq-parity.md`: a page with a file shows its title; an alias, a page that only links, tags or property values name, and a namespace parent with no file have no file, so no row points to them; a journal with a file shows its title in the graph's format, and one without a file has no row; a page written in another letter case shows its file's title; a page with `public:: false` is still a page in the app and shows its title; a file in a folder that `:hidden` in `logseq/config.edn` names is no page in Logseq, so its row keeps its path; the pages Logseq creates in every graph and for property keys have no file unless the graph writes one.

#### Scenario: References list pages by name

- **WHEN** LazyVim opens `pages/Recipes.md` of the fixture garden, with `pages/lemon-notes.md` titled `Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market` linking `[[Fruit/Apple]]`, and the user presses `gr` on `[[Fruit/Apple]]`
- **THEN** the rows start with `Recipes:`, `Fruit:`, `Jan 2nd, 2026:` and `Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market:`, and no row shows `.md`

#### Scenario: A narrow row keeps the page's own name

- **WHEN** the row for `pages/lemon-notes.md` has less room than its title
- **THEN** it starts with `…/Notes on Lemons and Limes From the Market`

#### Scenario: The preview shows the path

- **WHEN** the first row is selected
- **THEN** the preview's title is the row's file path, such as `journals/2026_01_02.md`

#### Scenario: A file outside the garden keeps its path

- **WHEN** a picker lists a Markdown file in the folder above the garden
- **THEN** its row shows the file's path

#### Scenario: The quickfix list shows page names

- **WHEN** the quickfix list holds an entry at line 1, column 3 of `pages/Fruit___Apple.md`, one at line 4 of `journals/2026_01_02.md` and one in a file outside the garden
- **THEN** the quickfix window shows `Fruit/Apple|1 col 3| An apple`, `Jan 2nd, 2026|4| TODO buy more` and the third entry's path

#### Scenario: Turn the names off

- **WHEN** the user presses `<leader>uR` in a garden buffer and then `gr`
- **THEN** the rows show file paths, and a second `<leader>uR` shows names again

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

