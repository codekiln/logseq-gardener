## Why

codekiln asked on 2026-12-28 why `lsg`'s Neovim plugin does nothing on Neovim's start screen, and suggested a Logseq-centred start screen when Neovim opens in a Logseq garden ([Issue #1685 · Start LazyVim in a Logseq garden with a Logseq-centred dashboard](https://github.com/codekiln/logseq-gardener/issues/1685)). Logseq Desktop opens a graph on its Journals view, with today's journal first. LazyVim opens on its dashboard, whose keys find files, not pages or journals, and the plugin's garden keys exist only in a page's buffer. A start screen that keeps LazyVim's dashboard and adds the garden's entry points fits both: the LazyVim reader keeps the screen they know, and gets Logseq's first moves one key away. We also weighed opening today's journal straight away, as Logseq does; a setting keeps that choice. The design's Context compares the options.

## What Changes

- When Neovim starts with no file in a folder inside a Logseq garden, LazyVim's dashboard gains a section named after the garden: `t` today's journal, `a` all pages, `F` review flashcards, `b` the LazyVim Logseq book, and the garden's recent pages.
- The dashboard's keys start `lsg lsp` for the garden when no page has started it, so the page picker and the journal work before any page is open.
- Outside a garden, and when Neovim starts on a file, the dashboard stays as LazyVim draws it.
- A new option, `start_screen`, chooses `"dashboard"` (the default), `"journal"`, which opens today's journal in place of the dashboard as Logseq does, or `false`, which leaves the dashboard alone.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds the garden start screen and the `start_screen` option.

## Impact

- `lazy.lua` adds an optional snacks.nvim spec that inserts the garden section into the dashboard's sections.
- A new `lua/lsg/dashboard.lua` builds the section and starts the garden's `lsg lsp` without a page.
- `lua/lsg/commands.lua` and `lua/lsg/cards.lua` use the garden's running client when the current buffer has none, as `:Lsg journal` already does.
- `lua/lsg/init.lua` adds the option; `doc/lsg.txt`, the audit page for journals, the Neovim Cheat Sheet and book lesson 01 describe the start screen.
- A new check in `mise run nvim:lazyvim-check` opens the dashboard in a garden and outside one.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
