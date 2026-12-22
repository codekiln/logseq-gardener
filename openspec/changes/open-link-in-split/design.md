## Context

Logseq 0.10.15 opens a page in the right sidebar on Shift-click and on `mod+shift+o` ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L507-L513), [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L217-L218)). The [rule for turning a Logseq feature into LazyVim](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/logseq-to-lazyvim.md) maps the right sidebar to a split.

Vim's own `Ctrl-w ]` splits and jumps to a tag, and Neovim sets `'tagfunc'` to the language server, so `Ctrl-w ]` already opens a linked page in a horizontal split. It stops with `E429` on a page with no file, because a tag jump needs the file to exist. LazyVim adds no key that opens a definition in a split: its `gd` runs the snacks picker, which jumps straight to a single result, so the picker's `Ctrl-v` never shows.

## Goals / Non-Goals

**Goals:** one key that opens the page or block under the cursor beside the current page, including a page with no file, and a Shift-click that does the same.

**Non-Goals:** a stack of pages in one sidebar window, as Logseq's sidebar keeps. Each `\s` opens its own window, and `Ctrl-w c` closes it.

## Decisions

- **`\s`, with `:Lsg split`.** Vim's `Ctrl-w ]` already exists but splits horizontally and fails on a page with no file, so the plugin adds a key under the local leader, as the rule says when Vim's key falls short. `s` is for Logseq's right **s**idebar and for the **s**plit that takes its place. `\v`, which would match Vim's `Ctrl-w v`, belongs to `:Lsg preview` from [PR #1332](https://github.com/codekiln/logseq-gardener/pull/1332), v for view. `\s` clashes with nothing in LazyVim, in lsg on `main` or in an open pull request.
- **To the right, always.** The key runs `rightbelow vsplit`, so the page opens where Logseq's sidebar sits whatever `'splitright'` says. LazyVim sets `'splitright'` anyway.
- **Ask first, split second.** The plugin asks the server for the definition before it splits, so a key on plain text, or on a link the server can't resolve, opens no empty window. It opens the answer with `vim.lsp.util.show_document`, which opens a page with no file as a new buffer and adds the link to the new window's jump list, so `Ctrl-o` there comes back.
- **Shift-click on `<S-LeftMouse>`.** Neovim's own Shift-click extends a selection on the press, so the plugin maps the press, as `<LeftMouse>` followed by the split. A Shift-click on plain text only places the cursor. Ghostty, Kitty, Alacritty and most macOS terminals keep Shift-click for their own text selection and send it to Neovim only when configured, such as Ghostty's `mouse-shift-capture = true`, so the key is the main route and the click is for people whose terminal passes it. The guide says so.
- **The link menu.** `\l` lists the split with its key, so a person who forgets `\s` finds it there.
- **Pages.** The split opens whatever go to definition opens, so it adds no rule about which pages exist, and the [Logseq parity](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/logseq-parity.md) cases are the ones go to definition already covers.

## Risks / Trade-offs

- A person who used Shift-click to extend a selection in a Logseq page loses it there. `keys = { link_shift_click = false }` brings it back.

## Open Questions

None.
