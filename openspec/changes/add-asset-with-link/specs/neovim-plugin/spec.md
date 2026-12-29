## ADDED Requirements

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
