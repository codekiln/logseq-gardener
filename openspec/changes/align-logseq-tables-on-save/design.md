## Context

codekiln, 2026-12-21, in [Issue #1435 · Align Markdown tables in Logseq pages on save, through lsg lsp formatting](https://github.com/codekiln/logseq-gardener/issues/1435): "it makes sense to add some lsg formatter for tables. maybe it could happen on buffer save. in time we may also have other things that are jacked into autoformatting. not sure if there's a convention for how to handle autoformatting." And: "it should be the sensible default that just works upon installation of lsg."

### What the existing formatters did to a real garden

A research session tried the existing tools on a copy of a real garden and wrote up the results in [logseq-encode-garden PR #949](https://github.com/codekiln/logseq-encode-garden/pull/949):

| Tool | What happened |
|---|---|
| dprint with its Markdown plugin | Replaced tabs with spaces, rewrote `~~~` fences, split `[[Page\|alias]]` text, and would have changed almost every file |
| mdtf | Skipped the tables inside bullets, aligned a "table" inside a `- ~~~` fence, and deleted cells after an unescaped pipe |
| rumdl, rule MD060 | Aligned plain CommonMark tables and found none of the garden's tables, because Logseq tables sit inside bullets |
| A short prototype that reads Logseq's Markdown | Aligned every ragged table, left code untouched, and formatting twice changed nothing |

Each failure comes from a tool that doesn't read Logseq's Markdown: fences that open on a bullet, `~~~` fences, `key:: value` lines and tables that start on a bullet. `lsg` already parses all of these with lsdoc, a Rust parser that reads Markdown the same way as mldoc, the parser inside Logseq. The prototype avoided these failures by reading bullets and fences itself, with regular expressions written for one garden. lsdoc does the same reading for any page, so the formatter builds on lsdoc.

### What Logseq does

Logseq 0.10.15 saves a table as typed. It has no command that aligns a table's columns, so this formatter is a LazyVim addition, and the Tables row of [lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing](../../../logseq-gardener-docs/pages/lsg___Ref___Logseq-Desktop-in-Neovim___Outline-Editing.md) marks it as one.

Logseq reads a table row as cells between pipes, and splits on every `|`, including one inside `[[...]]`, inside inline code and after a backslash. lsdoc does the same in `build_table_from_rows`, which calls `split('|')` on the row. A data row starts and ends with `|`.

### LazyVim's formatting convention

LazyVim formats through conform.nvim, by way of `LazyVim.format`. `<leader>cf` formats the buffer or a selection. Format on save is on by default and follows `vim.g.autoformat` and the buffer's `vim.b.autoformat`, which `<leader>uf` and `<leader>uF` switch. conform reads its formatters for a filetype from `formatters_by_ft`. When an entry lists no formatter, conform falls back to the language server's `textDocument/formatting`, and an entry may name the one client to use. LazyVim's `lang.markdown` extra lists prettier, `markdownlint-cli2` and `markdown-toc` for Markdown. `markdownlint-cli2 --fix` replaces Logseq's tabs with spaces, which is why the plugin's `keep_format` sets `vim.b.autoformat = false` in graph buffers today, and why `lsg lsp` advertises no formatting.

## Goals / Non-Goals

**Goals:**

- A user types a ragged table in a garden page and saves, and the columns line up, with nothing added to their config, in LazyVim and in plain Neovim.
- Every line outside an aligned table stays as written.
- Markdown outside a garden keeps LazyVim's behavior.
- To add a formatter, a developer adds a function to the SDK's `format` module, and `lsg lsp`, `lsg fmt` and the Neovim plugin use it with no other change.

**Non-Goals:**

- Format other Markdown, such as headings, list markers or blank lines. Each would be a later formatter, and each needs its own case for why Logseq's outline survives it.
- A separate switch for each formatter. With one formatter, one switch is enough.

## Decisions

### The formatter lives in the SDK and serves the editor and the command line

A new SDK module, `format`, returns the edits that format one page's text. Each edit replaces whole lines. Today the module holds one formatter, tables. The language server answers `textDocument/formatting` and `textDocument/rangeFormatting` with these edits, and `lsg fmt` applies them to files. A later formatter adds a function to the module and a requirement to `page-formatting`; the server, the command and the plugin pick it up unchanged, because each calls the module and not a formatter. This follows [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md), which puts an action that writes to the file in Rust, so every editor gets it.

Alternative: a conform formatter that runs `lsg fmt` on stdin. It would reach only conform users, and LazyVim's `<leader>cf` would need a conform entry the user adds.

### Find tables with lsdoc's parse

The formatter parses the page with lsdoc and takes the source lines of each table lsdoc finds. A table inside a code fence is code to lsdoc, so the formatter never sees it. A table that opens on a bullet, `- | a | b |`, and continues on the bullet's following lines, is one table. The formatter keeps everything on a line before its first `|`, such as tabs, `- ` or two spaces, as written, and rewrites the line from the first `|` to its end. A `#+TBLFM:` line after a table stays as written.

Alternative: the prototype's regular expressions. They were written against one garden, so a table in a shape that garden lacks could be read differently from Logseq, while lsdoc is tested against Logseq's own parser.

### Split cells at every `|` as Logseq does, and leave a table as written when padding would change what Logseq shows

A cell is the text between two pipes, trimmed of spaces, as Logseq reads it. When a row holds a `|` inside `[[...]]`, inside inline code or after a backslash, Logseq splits the cell there, while the writer meant one cell. Padding the split cells would put spaces inside the link or the code and change what it says. The formatter leaves such a table as written. The formatter also leaves a table as written when a row has no closing `|`, as a separator row sometimes has, or when the separator row holds a `+`. Rewriting either would change what Logseq shows.

Alternative: treat a pipe inside `[[...]]` as part of the cell, as the prototype did. The source would then line up in a way Logseq doesn't show, and the columns Logseq draws would still be off.

### Align by display width

Each column is as wide as its widest cell, at least three characters, so a separator row keeps `---`. Width is the cell's display width in a terminal: a wide CJK character or an emoji counts as two columns, and a combining mark as none, by the `unicode-width` crate. A row with fewer cells than the widest row gets empty cells, so every row has a pipe at each column. The separator row is rewritten as dashes to the column's width, keeping a `:` at either end, which sets the column's alignment. Cell text stays at the left of its cell, with spaces added on the right, whatever the column's `:` markers say. Logseq centers or right-aligns a column itself when it draws the table.

### `lsg fmt` aligns a garden's tables, and `lsg fmt --check` lists unaligned ones for CI

`lsg fmt` takes Markdown files, or with none, every page and journal of the garden at or above the current folder, read as the language server reads them. It writes each file whose tables change, and prints its path. `lsg fmt --check` writes nothing, prints each unaligned table as `path:line: table not aligned`, and exits with status 1 when it finds one, for pre-commit hooks and CI. Both honor `--format json`.

### The plugin formats on save from its own switch, not from `vim.b.autoformat`

In a buffer with the `lsg` client, the plugin adds a `BufWritePre` autocommand that asks the `lsg` client alone to format the buffer, when the new `format` option is on. `format` defaults to `true`. The switch `lsg_format`, on `<leader>uP` (P for page), flips it while Neovim runs, as `lsg_highlight` does for highlights.

`<leader>uP` sits under `<leader>u` beside LazyVim's own switches, as [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md) asks for a display switch, and LazyVim and its extras map no `<leader>uP`; `mise run nvim:lazyvim-check` checks that. LazyVim's `<leader>uf` and `<leader>uF` already switch LazyVim's own format on save, which the plugin keeps off in graph buffers, so reusing either would make one key mean two things. P for page names what gets formatted, and still fits when a later formatter uses the same switch.

The hook runs whatever `vim.b.autoformat` says, so tables line up in a garden page even where LazyVim's format on save is off: under `keep_format`, which turns it off to keep Logseq's tabs, and under a user's `FileType` autocommand that turns it off for all Markdown. The issue's acceptance tests ask for both cases.

Alternative: set `vim.b.autoformat = true` when the client attaches and let LazyVim's save hook run conform, routed to `lsg`. It overrides a setting the user made on purpose, and it breaks again whenever Neovim reads the file afresh, because `FileType` runs again after the client attached. It also does nothing in Neovim without LazyVim.

### `keep_format` routes conform to `lsg` in graph buffers

`<leader>cf` formats even when `vim.b.autoformat` is `false`, so without a change it would run markdownlint on a garden page. Under `keep_format`, when the client attaches and conform.nvim is installed, the plugin wraps conform's `formatters_by_ft.markdown` entry in a function: in a garden buffer it returns no formatter and names the `lsg` client, so conform formats with `lsg lsp` alone; in any other buffer it returns the entry as it was. The wrapper marks itself, so attaching again wraps once.

Alternative: map `<leader>cf` in graph buffers. A key that shadows LazyVim's own key breaks the rule in [Goals for work on lsg](../../../.rulesync/rules/goals.md) that `lsg`'s keys clash with nothing in LazyVim.

## Risks / Trade-offs

- [A table Logseq reads differently from lsdoc] → lsdoc is tested against mldoc's output; a difference is a parity bug in lsdoc, and the formatter changes only the lines lsdoc calls a table.
- [A save that blocks on a slow server] → the request has a timeout of one second, after which Neovim saves the text as it is.
- [conform's setup runs again after the plugin wrapped its Markdown entry, as when a user reloads the config] → until the `lsg` client attaches again, `<leader>cf` in a garden page runs LazyVim's Markdown formatters, which replace the page's tabs with spaces. The next attach wraps the entry again.
- [A wide character that the terminal draws at another width] → the source still lines up for most fonts; the rendered table in Logseq is unaffected either way.
