## 1. Formatter in the SDK

- [x] 1.1 Add the `format` module with the table formatter on lsdoc's parse, and the `unicode-width` dependency
- [x] 1.2 Leave a table as written when a row holds a pipe inside `[[...]]`, inline code or after a backslash, a row doesn't end with `|`, or a separator holds `+`
- [x] 1.3 Unit tests for each scenario in `page-formatting`, including idempotence and a table inside a `- ~~~` fence

## 2. Language server

- [x] 2.1 Advertise document and range formatting, and drop the comment that the server offers none
- [x] 2.2 Answer `textDocument/formatting` and `textDocument/rangeFormatting` in the negotiated encoding
- [x] 2.3 Server tests for both requests and the capabilities

## 3. Command line

- [x] 3.1 Add `lsg fmt [--check] [FILE...]` with human and JSON output and exit status 1 on an unaligned table under `--check`
- [x] 3.2 Document `lsg fmt` in `lsg help`, and replace "It offers no formatting." in the `lsp` help
- [x] 3.3 CLI tests for the check and the fix on a garden fixture

## 4. Neovim plugin

- [x] 4.1 Add the `format` option, the `BufWritePre` hook that formats with the `lsg` client alone, and the `lsg_format` switch on `<leader>uP`
- [x] 4.2 Under `keep_format`, wrap conform's Markdown entry so graph buffers format with `lsg` alone
- [x] 4.3 Neovim tests: save formats with `vim.b.autoformat = false`, the switch turns it off, a file outside a graph is untouched
- [x] 4.4 Run the acceptance tests in real LazyVim on a disposable graph and record the input and the diff in the pull request

## 5. Docs

- [x] 5.1 Update the tables row of the Logseq Desktop in Neovim audit as a LazyVim addition, and the Neovim Cheat Sheet
- [x] 5.2 Add the docs journal entry and the pull request's `## Changelog`
