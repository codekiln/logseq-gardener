## Why

A Markdown table typed in a Logseq page has ragged columns, and codekiln wants them to line up on save with no setup ([Issue #1435](https://github.com/codekiln/logseq-gardener/issues/1435)). A formatter here must change table lines and nothing else: Logseq's outline depends on tabs, code fences and `key:: value` lines staying as written. A research session tried the existing formatters on a copy of a real garden ([logseq-encode-garden PR #949 · table alignment report and a garden test of the top tools](https://github.com/codekiln/logseq-encode-garden/pull/949)). dprint rewrote tabs and fences, mdtf aligned a "table" inside a code fence and deleted cells, and rumdl found none of the tables, because Logseq tables sit inside bullets. `lsg` already parses Logseq's Markdown the way Logseq does, so it finds the same tables Logseq shows. Serving the formatter from `lsg lsp` lets LazyVim's `<leader>cf` use it, and a later formatter needs only a new function in the SDK.

## What Changes

- Add a table formatter to the SDK that finds tables with `lsg`'s own parse, pads each cell so the columns line up, and changes only the table lines. Formatting twice gives the same text.
- `lsg lsp` answers `textDocument/formatting` and `textDocument/rangeFormatting` with the formatter's edits, and advertises both.
- Add `lsg fmt`, which aligns the tables of the given files, or of every page and journal in the garden, and `lsg fmt --check`, which lists each table that needs aligning and exits with status 1 when it finds one, for pre-commit hooks and CI.
- In a Logseq graph buffer, the Neovim plugin formats with `lsg lsp` before each save, on by default. A new `format` option and an `lsg_format` switch on `<leader>uP` turn it off and on. The plugin aligns tables on save whatever `vim.b.autoformat` says, so a config that turns off Markdown formatting still gets aligned tables in its gardens.
- With `keep_format`, LazyVim's `<leader>cf` in a Logseq graph buffer runs only `lsg lsp`'s formatting: the plugin routes conform.nvim's Markdown formatters to the `lsg` client in graph buffers and leaves other Markdown buffers to their own formatters.
- Update the Tables row of [lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing](../../../logseq-gardener-docs/pages/lsg___Ref___Logseq-Desktop-in-Neovim___Outline-Editing.md), the Neovim Cheat Sheet and the docs journal.

## Capabilities

### New Capabilities

- `page-formatting`: what the formatter changes in a Logseq page, which tables it aligns and which it leaves as written, and the `lsg fmt` command.

### Modified Capabilities

- `language-server`: the server advertises and answers document and range formatting.
- `neovim-plugin`: format on save in a Logseq graph buffer, the `format` option and its switch, and conform.nvim routed to `lsg lsp` under `keep_format`.

## Impact

- `crates/logseq-gardener-sdk`: a new `format` module, and the `unicode-width` crate for the width of wide characters.
- `crates/logseq-gardener-lsp`: the formatting handlers and capabilities.
- `src/cli.rs` and `src/help.rs`: the `fmt` command and its help.
- `lua/lsg/`: `init.lua`, `display.lua`, `toggle.lua`, and a new `format.lua`.
- Tests in Rust and in Neovim, and the docs in `logseq-gardener-docs/`.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
