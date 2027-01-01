---
root: false
targets: ["*"]
description: "What each kind of Logseq Desktop feature becomes in LazyVim with lsg"
---

# Turn a Logseq feature into idiomatic LazyVim

Use this rule when you design how a Logseq Desktop feature works in Neovim with `lsg`. Find the row for the kind of feature, and build what the right column says. The result should feel native to a LazyVim user, the kind of reader Dusty Phillips writes for in [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/).

| Logseq has | LazyVim gets |
|---|---|
| a keyboard shortcut | Vim's own key when Vim already does it, such as `>>` or `zc`; otherwise a buffer-local key under `<localleader>` with a which-key name and a mnemonic, plus a `:Lsg` subcommand |
| a menu, dialog or search box | a snacks picker through `vim.ui.select`, or a command line with completion |
| the right sidebar or a references panel | a split or the quickfix list |
| a view of several pages one after another, such as the Journals view | one buffer that shows them in order, with `lsg lsp` attached for completion. You write in each page's lines, and `:w` saves each page you changed to its own file, as grug-far.nvim writes edited results back. `:w` saves nothing when a line between the pages changed, such as a linked reference. `<CR>` opens the page under the cursor at that line, and the view shows saved changes when you come back to it |
| an action that writes to the file, such as `collapsed::` or `id::` | a server command in `lsg lsp`, so the edit lives in Rust and every editor gets it |
| an edit of the selected text alone, such as bold or a link made from a selection | a visual-mode key that runs a `:Lsg` subcommand with a range, and the plugin's Lua makes the edit, since only the editor holds the selection, as `\l` and `\fb` do |
| an operating-system integration, such as the clipboard | the approach of the plugin LazyVim users already use for it, credited, before code of `lsg`'s own |
| a setting in `config.edn` | the same setting, read from `config.edn` |
| a display switch, such as `t w` for wide mode or `t d` for document mode | an option in `require("lsg").setup()`, plus a `Snacks.toggle` with an `lsg_` id and a buffer-local `<leader>u` key, as LazyVim's own switches have |

Build the feature to do what Logseq 0.10.15 does, as codekiln asks in [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md), and use this table to choose how a LazyVim user reaches it. For a feature that decides which pages `lsg` knows, also follow [Logseq parity](logseq-parity.md). When codekiln wants a feature to work differently from Logseq, build the difference as a setting that is off by default, and record codekiln's choice under a `# Decision:` heading on Parity-With-Logseq.

## Update the feature's Logseq Desktop in Neovim page

When a pull request changes what a person can do in Neovim, update the feature's page under [lsg/Ref/Logseq-Desktop-in-Neovim](https://codekiln.github.io/logseq-gardener/lsg/Ref/Logseq-Desktop-in-Neovim/) in the same pull request, such as `logseq-gardener-docs/pages/lsg___Ref___Logseq-Desktop-in-Neovim___Tags.md` for a change to tags. In the row for what the person does, change the Neovim cell, the status and the Learn it link to match the change, or add a row when none covers it. When the change closes a gap, delete the gap's row from the feature page's Gaps and plans table. Then check the feature's status in the Features table on lsg/Ref/Logseq-Desktop-in-Neovim, and change it when the feature page no longer matches, such as from Partly to Works when the last gap closes. `mise run docs:check` notices a new key or `:Lsg` command that no row names, and misses a key whose behavior changed or a gap closed without a new key, so make these edits by hand.

## Grow the table

When a feature fits no row, add a row in the same pull request as the feature, so the next agent finds the answer here.

codekiln asked for this rule on 2026-12-20, in [Issue #1301 · Add a rule for turning a Logseq feature into idiomatic LazyVim](https://github.com/codekiln/logseq-gardener/issues/1301), so agents can converge on a feature without codekiln specifying each translation.
