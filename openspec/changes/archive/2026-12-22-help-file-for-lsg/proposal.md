## Why

A LazyVim user who installs a plugin expects `:help <plugin>` to answer what the plugin adds. Today `:help lsg` says "E149: No help for lsg", so the reader has to leave Neovim for the documentation site to find a key, a `:Lsg` subcommand or a setup option, and nothing in Neovim tells them `:Lsg tutorial` opens the book. [Issue #1197 · Take the lsg tutorial inside Neovim with :Tutor lsg, and find it from :help lsg](https://github.com/codekiln/logseq-gardener/issues/1197) asks for the help page; its `:Tutor` half was settled by `:Lsg tutorial` in PR #1537.

## What Changes

- Add `doc/lsg.txt`, a Vim help file, so `:help lsg` opens an introduction that points to `:Lsg tutorial` and the documentation site, and `:help` finds a tag for each `:Lsg` subcommand, each key the plugin adds and each setup option.
- Generate the file from the docs graph and the plugin: the plugin says which keys, subcommands and options exist; the key pages under `lsg/Keymap` and the How-To [lsg/How-To/Edit-a-Logseq-Graph-in-Neovim] give the text. `mise run nvim:help` writes it.
- `mise run docs:check` fails when `doc/lsg.txt` differs from what the generator writes, when a key, subcommand or option has no text in the docs graph to take, and when a tag in the file does not resolve with `:help`.
- Complete the How-To's `:Lsg` command table and option list, which miss newer subcommands such as `:Lsg tutorial` and `:Lsg zoom`, so they can be the source.
- Mark the audit's Help page row for `:help lsg` as Works.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds the requirement that the plugin ships a Vim help file generated from the docs graph and kept in step with the plugin by `docs:check`.

## Impact

- New `doc/lsg.txt` and `.mise/tasks/nvim/help`; `scripts/docs.py` gains the generator and its checks.
- `logseq-gardener-docs/pages/lsg___How-To___Edit-a-Logseq-Graph-in-Neovim.md`, the Help audit page and the cheat sheet.
- `.gitignore` gains `/doc/tags`, which `:helptags` writes beside the help file.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
