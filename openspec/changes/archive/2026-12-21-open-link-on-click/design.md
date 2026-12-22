## Context

Logseq 0.10.15 opens a page when a person clicks its link, and opens it in the right sidebar on Shift-click ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L503-L524)). LazyVim sets `mouse=a` and maps no left-click key of its own. Neovim already maps `<C-LeftMouse>` to `CTRL-]`, which follows the link through the language server, and its right-click menu offers "Go to definition" when a language server is attached. Plugins that open things on click, such as snacks.nvim's picker and trouble.nvim, use `<2-LeftMouse>` in their own windows, where nobody edits text.

In a terminal, the modifiers that reach Neovim vary: macOS terminals keep Cmd-click for URLs and usually report Ctrl-click as a right-click, and Ghostty, Kitty and Alacritty keep Shift-click to select text past the application. A plain click reaches Neovim in each of them.

## Goals / Non-Goals

**Goals:** a click on a link opens it as `gd` does, with `Ctrl-o` coming back, and a click or drag anywhere else behaves as before.

**Non-Goals:** a modified click that opens the link beside the current page, as Logseq's Shift-click opens the right sidebar. [Issue #1323 · Open the page or block under the cursor in a split](https://github.com/codekiln/logseq-gardener/issues/1323) adds that split, and the click for it can come with it once a modifier is found that reaches Neovim in the common terminals.

## Decisions

- **A plain click, on release.** The plugin maps `<LeftRelease>` in normal mode. The press has already placed the cursor where the click landed. A drag starts visual mode before the release, so the normal-mode map does not run and the drag selects text as before. In insert mode the map does not run either, so a click while typing only moves the cursor, as in Logseq, where a click inside the block being edited places the caret.
- **Only on a link.** The map asks the server for the link under the cursor, the same request `ir`, `ar` and `\l` use, and runs go to definition only when there is one. A click on plain text, or past the end of a line where Neovim puts the cursor on the last character, opens nothing and shows no "No locations found" message. A block's own `id::` value is the block itself, so a click there opens nothing.
- **Go to definition, as the menu uses.** The map calls `vim.lsp.buf.definition()`, which `\l` already runs for "Open the page". Go to definition adds the place to the jump list, so `Ctrl-o` comes back. It also opens a page with no file as a new buffer, as `gd` does.
- **A key in `keys`, named `link_click`.** It sits with the other link keys, so a person who wants a click only to move the cursor sets it to `false`, as for any other key.
- **'winfixbuf'.** Go to definition stops with `E1513` in a window with `'winfixbuf'` set. Until [Issue #1198 · Open pages in another window when the current one has winfixbuf](https://github.com/codekiln/logseq-gardener/issues/1198) decides where such a window opens pages, a click there only places the cursor, so a click never shows an error. When #1198 lands, the click can follow `gd`.
- **Mnemonic.** A click has no key to remember. The book says so and ties it to the click a Logseq user already makes.
- **Pages.** The click opens whatever go to definition opens, so it adds no rule about which pages exist, and the [Logseq parity](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/logseq-parity.md) cases are the ones go to definition already covers.

## Risks / Trade-offs

- A person who clicks a link to place the cursor in it, to edit the link, now leaves the page. They can click beside the link, or press `i` first, or turn `link_click` off. Logseq behaves the same way outside editing.
- The map waits for the server's answer on each click in normal mode, up to the timeout the other link keys use. The server answers from memory, so the wait is short.

## Open Questions

None.
