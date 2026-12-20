## MODIFIED Requirements

### Requirement: The Lsg command

`:Lsg` SHALL take the subcommands `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task`, `priority` and `image`, and `:Lsg <Tab>` SHALL list them. `:Lsg` SHALL take a line range, which only `task` and `priority` use. Each SHALL run its server command in the current buffer's `logseq_gardener` client:

- `journal [day]` runs `lsg.openJournal` with the day, `today` when none is given, and the current buffer's URI. The day is `today`, `tomorrow`, `yesterday`, `next`, `previous` or a date.
- `page [name]` runs `lsg.openPage` with the name. With no name, it types `:Lsg page ` on the command line, as `<localleader>p` does, and the person types the name there. The command line completes names with the server's `lsg.pageNames` answer for the text typed so far.
- `hierarchy` runs `lsg.namespacePages` with the current buffer's URI, offers the answer with `vim.ui.select`, marking a page without a file `(no file)`, and opens the page picked.
- `status` sends `lsg/status` and shows the Logseq graph root, the number of pages and the server's version.
- `unlinked` runs `lsg.unlinkedReferences` with the current buffer's URI and puts the answer in the quickfix list, or says there are none.
- `ref` and `embed` run `lsg.blockReference` at the cursor and put the reference, or the embed, in the unnamed register and the system clipboard.
- `task` runs `lsg.cycleTask` at the cursor, or with a line range from the start of its first line to the start of the line after its last.
- `priority {A,B,C}` runs `lsg.setPriority` with the letter, at the cursor or with a line range.
- `image` runs `lsg.assetLink` and pastes the clipboard's image, as `Paste the clipboard's image into the page` says.

A subcommand in a buffer with no `logseq_gardener` client SHALL say so and do nothing. A subcommand whose server command the client's `executeCommandProvider` lacks SHALL say that the running `lsg` is too old for it.

#### Scenario: Open a journal without a file

- **WHEN** `:Lsg journal 2026-01-04` runs in the fixture Logseq graph
- **THEN** the current buffer is `journals/2026_01_04.md`, and the Logseq graph holds no such file

#### Scenario: `:Lsg page` with no name

- **WHEN** a user types `:Lsg page` and presses Enter
- **THEN** the command line reads `:Lsg page `, and no prompt opens

#### Scenario: Complete the subcommands

- **WHEN** a user types `:Lsg ` and presses Tab
- **THEN** the completion lists `journal`, `page`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task`, `priority` and `image`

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
| `<localleader>yr` | normal | `:Lsg ref` |
| `<localleader>ye` | normal | `:Lsg embed` |
| `<localleader>t` | normal, visual | `:Lsg task` |
| `<localleader>a`, `<localleader>b`, `<localleader>c` | normal, visual | `:Lsg priority A`, `B`, `C` |
| `<localleader>i` | normal | `:Lsg image` |

When which-key is installed, the plugin SHALL name the group at `<localleader>` `logseq` and the group at `<localleader>j` `journal` and the group at `<localleader>y` `copy block` in that buffer. The description of `<localleader>t` SHALL name the task markers of both of Logseq's workflows, `TODO` or `LATER`, `DOING` or `NOW`, and `DONE`, so it is true whichever workflow `:preferred-workflow` sets and a search for "todo" or "task" in LazyVim's keymap picker finds the key. The option `keys` SHALL map each action name to a key, and `false` SHALL leave that key unset. A buffer without the client SHALL have none of these keys.

#### Scenario: Keys in a Logseq page

- **WHEN** the client attaches to `pages/Recipes.md` in LazyVim, whose `maplocalleader` is `\`
- **THEN** `\jj`, `\t`, `]j` and `\i` are mapped in that buffer, with the descriptions `Today's journal`, `Next task state (TODO/LATER, DOING/NOW, DONE)`, `Next journal` and `Paste clipboard image`

#### Scenario: Change and remove keys

- **WHEN** `setup` runs with `keys = { journal_today = "<localleader>d", task = false }`
- **THEN** a Logseq graph buffer maps `\d` to today's journal, and leaves `\jj` and `\t` unmapped

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** Neovim opens a Markdown file outside a Logseq graph
- **THEN** `\jj` is unmapped in that buffer

## ADDED Requirements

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
