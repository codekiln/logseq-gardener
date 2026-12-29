## Context

Logseq 0.10.15 has three commands that act on the current page's file: open it in the default app (`mod+d mod+a`, Electron's `shell.openPath`), show it in its folder (`mod+d mod+i`, Electron's `shell.showItemInFolder`), and copy its full path (no default key). Each warns "No file found" when the page has no file. In the Journals view, Logseq falls back to the page of the block being edited ([`util/page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/page.cljs#L14-L21)).

[Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md) says an operating-system integration follows the plugin LazyVim users already use. LazyVim's file explorer, from snacks.nvim, opens a file in its system app with `o`, which calls Neovim's `vim.ui.open`, and copies a file's path with `y`, which sets a register.

## Goals / Non-Goals

**Goals:**

- A key and a `:Lsg` command for each of Logseq's three commands, with which-key names.
- Work on macOS, Linux and Windows without a new dependency.

**Non-Goals:**

- Logseq's "copy page URL" command, which copies a `logseq://` link that only the Logseq app opens.
- Revealing the file in LazyVim's own explorer: `<Space>e` already does that.

## Decisions

- **Open with `vim.ui.open`**, as snacks.nvim's explorer `o` does. It picks `open`, `xdg-open`, `wslview` or `explorer` for the system, so `lsg` adds no code of its own for it.
- **Show in folder with the system's reveal command**: `open -R` on macOS and `explorer.exe /select,` on Windows, which select the file as Electron does. Elsewhere `vim.ui.open` opens the folder. Linux has no standard command that selects a file; the FreeDesktop D-Bus call Electron uses needs `dbus-send` and a file manager that answers it, and opening the folder is what Electron falls back to.
- **Copy into the unnamed and `+` registers**, as `\yp` copies the page's name, so `p` and the system clipboard both have it.
- **Keys:** `\o`, o for open, and `\O`, the bigger open, the folder around the file. `\yf`, y for copy and f for file, sits in the copy group beside `\yp` for the page name. Logseq's `mod+d` chords have no mnemonic to keep, and none of these keys is taken in `lsg` or LazyVim.
- **Commands:** `:Lsg open`, `:Lsg open folder` and `:Lsg path`, beside `:Lsg name`.
- **In the plugin, not the server:** the buffer already knows its file, and the actions run system programs, so a server command would add a round trip and nothing else. The keys need no server command.
- **Journals view:** the page that `<CR>` would open from the line under the cursor: its journal, or on a linked reference the page that holds it, as Logseq falls back to the page of the block being edited. A journal there with no file warns `No file found`, and a line that opens nothing, such as a heading, warns `No page under the cursor`.

## Risks / Trade-offs

- [`vim.ui.open` needs Neovim 0.10] → `lsg` already requires 0.12 or later.
- [A buffer whose file was deleted] → the action checks the file on disk and warns `No file found`, as Logseq does for a page with no file.
