## Context

LazyVim maps its display switches under `<leader>u` with `Snacks.toggle`, which shows each switch's state in which-key. snacks.nvim's Zen mode reads a `toggles` table of toggle ids, sets each when Zen opens and restores each when it closes. lsg's display settings were read once in `setup()`: the line through finished tasks was an empty highlight group defined at start-up, and Logseq's highlight colour was only defined when `highlight` was on.

## Goals / Non-Goals

**Goals:**

- Each switch works from a key, from Zen and from `setup()`, and a colour scheme loaded later keeps its state.
- A person without snacks.nvim keeps every key.

**Non-Goals:**

- A switch for folding by block, which changes window options and closes folds, so turning it back on would not restore the folds a person had.

## Decisions

### Register switches only when snacks.nvim is installed

`setup()` calls `require("lsg.toggle").register()`, which calls `Snacks.toggle.new` for each id when `require("snacks")` succeeds. When snacks.nvim is missing, `register()` returns without registering anything, and each key flips its setting itself and reports the new state with `vim.notify`. snacks.nvim stays optional for lsg.

### Switch the highlight groups, not the server's tokens

The line through finished tasks comes from `@lsp.mod.deprecated.markdown`; Logseq's highlight from `LsgHighlight`. Turning a switch off saves its highlight group's definition and defines the group empty. Turning the switch on puts the saved definition back, or clears the empty group when nothing had defined it, so a colour scheme's own colours return. The `LspTokenUpdate` handler now always marks `string` tokens with `LsgHighlight`, so turning the highlight on needs no new request to the server.

Alternative considered: stop marking tokens when off and ask the server for fresh tokens when on. That costs a request per buffer for a change only the colour needs.

### Map `<leader>uX` and `<leader>uH` only in Logseq graph buffers

`X` crosses out, for the line through finished tasks; `H` is for highlight, as lowercase `h` is LazyVim's inlay hints. Both letters are free in LazyVim and its extras, which `mise run nvim:lazyvim-check` checks. The keys are set only in Logseq graph buffers, where the switches mean something, as lsg's other keys are. The page counts get no default key: no letter has a clear mnemonic, and Zen is the main reason to switch them.

### Switch the page counts per buffer

`lsg_codelens` reads and sets `vim.lsp.codelens` for the current buffer, as snacks.nvim's own `inlay_hints` toggle does, so Zen changes only the page it shows.

## Risks / Trade-offs

- [When `<leader>` and `<localleader>` are both Neovim's default `\`, the unlinked-references key `\u` and the new keys `\uX` and `\uH` start with the same keys, so Neovim waits `timeoutlen` after `\u` before it lists the unlinked references] → LazyVim sets `<leader>` to Space, so a LazyVim user never meets the wait. A person who does can set `toggle_strikethrough` and `toggle_highlight` to `false` in `keys`.
