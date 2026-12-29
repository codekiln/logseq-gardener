## Context

**Decision:** keep LazyVim's dashboard and add a section for the garden to it when Neovim starts with no file inside a Logseq garden. The section's keys open today's journal, find a page, review flashcards, open the book and reopen recent pages. A `start_screen` option opens today's journal in place of the dashboard, as Logseq does, or turns the section off.

**What the reader sees today.** LazyVim opens on snacks.nvim's dashboard: a header, keys such as `f` Find File, `g` Find Text and `r` Recent Files, and the startup time. The plugin turns itself on per Markdown buffer inside a garden, so the dashboard buffer, which has no file, gets no `lsg lsp` and no garden keys. Only `:Lsg tutorial` works there.

**What Logseq 0.10.15 does.** Opening a graph shows the Journals view, with today's journal first and the days before it below ([`route.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/route.cljs#L205-L212), [`journal.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L26-L93)). The left sidebar offers Journals, Flashcards, Graph view and All pages, and lists the pages visited recently ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs)).

**Options weighed.**

| Option | For | Against |
| --- | --- | --- |
| A garden section on LazyVim's dashboard (chosen) | The reader keeps the screen and keys LazyVim taught them; Logseq's entry points are one key away; codekiln asked for a Logseq-centred start screen | It is a dashboard of entry points, not Logseq's Journals view |
| Open today's journal at start, as Logseq does | Matches Logseq exactly | Hides LazyVim's dashboard, and its session and recent-file keys, in every garden; a reader who opened Neovim to fix `logseq/config.edn` lands in a journal |
| Replace the dashboard's keys with Logseq's | One screen, no duplicate searches | Takes away LazyVim's keys the reader already knows, against LazyVim's conventions |

The journal option stays one setting away, `start_screen = "journal"`, because some readers want Logseq's behaviour.

## Goals / Non-Goals

**Goals:**

- A LazyVim reader who starts Neovim in their garden reaches today's journal, a page, their flashcards and the book from the dashboard, with no configuration.
- LazyVim's dashboard stays as it is outside a garden and when Neovim starts on a file.
- The keys clash with none of LazyVim's dashboard keys.

**Non-Goals:**

- Show several journals one after another, as Logseq's Journals view does; [Issue #1393](https://github.com/codekiln/logseq-gardener/issues/1393) plans that, and the `j` key will open it once it exists.
- Read `:default-home` from `logseq/config.edn`, which names a page Logseq opens in place of the Journals view.

## Decisions

### Add the section through `lazy.lua`, as the plugin's blink.cmp settings are added

The plugin's `lazy.lua` already adds specs for blink.cmp and nvim-lint beside the plugin's own spec, so a lazy.nvim install needs no extra lines. It gains an optional spec for `folke/snacks.nvim` whose `opts` function inserts one section generator after the dashboard's header. snacks.nvim calls a generator each time it draws the dashboard, and the generator returns nothing outside a garden, so the dashboard outside a garden is LazyVim's own. When `opts.dashboard.sections` is unset, the function starts from snacks.nvim's default sections, which LazyVim uses.

Alternative: change `Snacks.config.dashboard` from `setup()` at run time. The dashboard may draw before `setup()` runs, and the change would depend on snacks.nvim's internals.

### Find the garden from the working folder

The section looks for `logseq/config.edn` at or above Neovim's working folder, with the same search a page's buffer uses. Starting Neovim on a file opens no dashboard, so a file argument keeps today's behaviour without a check of its own.

### Keys: `j`, `p`, `F`, `b`, and numbers for recent pages

LazyVim's dashboard uses `f`, `n`, `g`, `r`, `c`, `s`, `x`, `l` and `q`. The section takes `j` for journal and `p` for page, the letters of the buffer keys `\jj` and `\p`. Flashcards would take `f`, which is Find File, so it takes `F`, the flashcard key `\f` with Shift. `b` opens the book, as `:Lsg tutorial` does. The garden's recent pages, the files under the garden in Neovim's recent files, take snacks.nvim's automatic keys, `1` to `5`, as LazyVim's recent-files sections do. Logseq's left sidebar lists recent pages the same way.

### Start the garden's server from the dashboard

The page picker, the journal and the flashcards need `lsg lsp`. A key on the dashboard starts it with `vim.lsp.start(config, { attach = false })`, using the configuration the plugin gave `vim.lsp.config` and the garden as its root. Neovim reuses that client when the first page of the garden opens, because the name and root match. `:Lsg page` and `:Lsg cards` use the garden's running client when the current buffer has none, as `:Lsg journal` already does.

### `start_screen` in `require("lsg").setup()`

`start_screen = "dashboard"` is the default. `"journal"` opens today's journal when the dashboard would open in a garden, as Logseq opens its Journals view. `false` leaves the dashboard as LazyVim draws it. The option follows the logseq-to-lazyvim rule's row for a display switch, minus the toggle, because a start screen shows once per start.

## Risks / Trade-offs

- [A reader's own snacks.nvim config replaces `dashboard.sections` after `lazy.lua` runs] → The section is missing, and LazyVim's dashboard shows as before; `:help lsg-start-screen` names the generator to add by hand.
- [snacks.nvim renames its dashboard API] → The check in `mise run nvim:lazyvim-check` draws the dashboard and fails.
- [Starting `lsg lsp` reads the whole garden before the first key works] → The journal opens when the server is ready, as it does from a page; the start screen itself does not wait.
