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

`require("lsg.toggle").register()` runs in `setup()` and calls `Snacks.toggle.new` for each id when `require("snacks")` succeeds. Without snacks.nvim it does nothing, and each key flips the setting with `vim.notify`. lsg adds no dependency.

### Switch the highlight groups, not the server's tokens

The line through finished tasks comes from `@lsp.mod.deprecated.markdown`; Logseq's highlight from `LsgHighlight`. Each switch changes its group: off defines it empty, on clears the empty group or restores the definition it had, so a colour scheme's definition survives a round trip. The `LspTokenUpdate` handler now always marks `string` tokens with `LsgHighlight`, so turning the highlight on needs no new request to the server.

Alternative considered: stop marking tokens when off and ask the server for fresh tokens when on. That costs a request per buffer for a change only the colour needs.

### Keys `<leader>uX` and `<leader>uH`, buffer-local

`X` crosses out, for the line through finished tasks; `H` is for highlight, as lowercase `h` is LazyVim's inlay hints. Both letters are free in LazyVim and its extras, which `mise run nvim:lazyvim-check` checks. The keys are set only in Logseq graph buffers, where the switches mean something, as lsg's other keys are. The page counts get no default key: no letter has a clear mnemonic, and Zen is the main reason to switch them.

### Code lens switch is per buffer

`lsg_codelens` reads and sets `vim.lsp.codelens` for the current buffer, as snacks.nvim's own `inlay_hints` toggle does, so Zen changes only the page it shows.

## Risks / Trade-offs

- [A person who leaves `<leader>` and `<localleader>` both as Neovim's default `\` gets `\u`, unlinked references, waiting for a possible `\uX`] → LazyVim sets `<leader>` to Space. Either key can be set to `false` in `keys`.
