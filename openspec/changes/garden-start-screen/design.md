## Context

**Decision:** keep LazyVim's dashboard and add a section for the garden to it when Neovim starts with no file inside a Logseq garden. The section's keys open today's journal, list all pages, review flashcards, open the book and reopen recent pages. A `start_screen` option opens today's journal in place of the dashboard, as Logseq does, or turns the section off.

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

- Show several journals one after another, as Logseq's Journals view does; [Issue #1393](https://github.com/codekiln/logseq-gardener/issues/1393) plans that, and the `t` key will open it once it exists.
- Read `:default-home` from `logseq/config.edn`, which names a page Logseq opens in place of the Journals view.

## Decisions

### Add the section through `lazy.lua`, as the plugin's blink.cmp settings are added

The plugin's `lazy.lua` already adds specs for blink.cmp and nvim-lint beside the plugin's own spec, so a lazy.nvim install needs no extra lines. It gains an optional spec for `folke/snacks.nvim` whose `opts` function inserts one section generator after the dashboard's header. snacks.nvim calls a generator each time it draws the dashboard, and the generator returns nothing outside a garden, so the dashboard outside a garden is LazyVim's own. When `opts.dashboard.sections` is unset, the function starts from snacks.nvim's default sections, which LazyVim uses.

Alternative: change `Snacks.config.dashboard` from `setup()` at run time. The dashboard may draw before `setup()` runs, and the change would depend on snacks.nvim's internals.

### Find the garden from the working folder

The section looks for `logseq/config.edn` at or above Neovim's working folder, with the same search a page's buffer uses. Starting Neovim on a file opens no dashboard, so a file argument keeps today's behaviour without a check of its own.

### Keys: `t`, `a`, `F`, `b`, and numbers for recent pages

LazyVim's dashboard uses `f`, `n`, `g`, `r`, `c`, `s`, `x`, `l` and `q`, and its extras add more, such as `p` for Projects in the snacks_picker extra and `P` in the project extra. snacks.nvim maps a dashboard key with `nowait` in the dashboard buffer, so the section also leaves Vim's motions `h`, `j`, `k` and `l` alone, as snacks.nvim's automatic keys do: `j` would stop moving the cursor down. The section takes `t` for **t**oday's journal. `p`, the letter of the page key `\p`, is taken, so the page picker takes `a`, for Logseq's All pages in its left sidebar. Flashcards would take `f`, which is Find File, so it takes `F`, for Logseq's Flashcards and the flashcard key `\f` with Shift. `b` opens the book, as `:Lsg tutorial` does. The garden's recent pages, the files under `pages/` and `journals/` in Neovim's recent files, show their page names and take automatic keys, `1` to `5`, as snacks.nvim's `recent_files` section does. Logseq's left sidebar lists recent pages the same way.

### Start the garden's server from the dashboard

The page picker, the journal and the flashcards need `lsg lsp`. A key on the dashboard starts it with `vim.lsp.start(config, { attach = false })`, using the configuration the plugin gave `vim.lsp.config` and the garden as its root. Neovim reuses that client when the first page of the garden opens, because the name and root match. The section's keys hand that client to `:Lsg journal`, `:Lsg page` and `:Lsg cards`, so a second garden's running client never answers. Typed by hand in a buffer with no client, `:Lsg page` uses any running client, as `:Lsg journal` already does.

### `start_screen` in `require("lsg").setup()`

`start_screen = "dashboard"` is the default. `"journal"` opens today's journal when Neovim starts with no file in a garden, as Logseq opens its Journals view. The journal opens once the garden's server is ready; until then the dashboard's section shows one line, Opening today's journal… `false` leaves the dashboard as LazyVim draws it. The option follows the logseq-to-lazyvim rule's row for a display switch, minus the toggle, because a start screen shows once per start.

## Risks / Trade-offs

- [A reader's own snacks.nvim config replaces `dashboard.sections` after `lazy.lua` runs] → The section is missing, and LazyVim's dashboard shows as before; `:help lsg-option-start_screen` names the section to add by hand.
- [snacks.nvim renames its dashboard API] → The check in `mise run nvim:lazyvim-check` draws the dashboard and fails.
- [Starting `lsg lsp` reads the whole garden before the first key works] → The journal opens when the server is ready, as it does from a page; the start screen itself does not wait.
