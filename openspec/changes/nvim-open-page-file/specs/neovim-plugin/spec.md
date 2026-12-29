## ADDED Requirements

### Requirement: Open the page's file in its app or folder

`:Lsg open` and its key SHALL open the current page's file in the app the operating system uses for it, as Logseq 0.10.15's `mod+d mod+a` does ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L862-L867)). `:Lsg open folder` and its key SHALL show the file in its folder in the system's file manager, selected where the system can select it, as `mod+d mod+i` does ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L878-L883)). When the page has no file on disk, each SHALL warn `No file found`, as Logseq does, and open nothing.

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

#### Scenario: The journal under the cursor in the Journals view

- **WHEN** `\o` is pressed on a line of the 2026-12-28 journal in the Journals view
- **THEN** Neovim opens `journals/2026_12_28.md` in its app

### Requirement: Copy the page's file path

`:Lsg path` and its key SHALL copy the full path of the current page's file to the unnamed register, and to the `+` register when Neovim has a clipboard, as Logseq 0.10.15's copy-current-file command does ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L869-L876)). When the page has no file on disk, it SHALL warn `No file found` and copy nothing. In the Journals view it SHALL copy the path of the journal under the cursor.

#### Scenario: Copy a page's path

- **WHEN** `\yf` is pressed in `pages/lsg___How-To___Run-a-Release.md` of a graph at `~/garden`
- **THEN** the unnamed register holds the full path `~/garden/pages/lsg___How-To___Run-a-Release.md`, with `~` expanded
