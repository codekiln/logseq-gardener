## Context

`:Lsg page` with no name asks for the name with `vim.ui.input`. LazyVim sets `vim.ui.input` to Snacks' input, which opens a one-line window whose buffer has `buftype=prompt`. In [snacks.nvim commit c3c86b1f](https://github.com/folke/snacks.nvim/blob/c3c86b1f/lua/snacks/input.lua), that window turns blink.cmp off (`completion = false`), and `<Tab>` calls `getcompletion()` with the last space-separated word only. blink.cmp v1.10.2 also turns itself off in any `buftype=prompt` buffer ([config/init.lua](https://github.com/Saghen/blink.cmp/blob/78336bc8/lua/blink/cmp/config/init.lua#L144)). So the prompt lists nothing as a person types, and `<Tab>` on `Person/Tiago F` would complete `F` alone.

The `:` command line does complete page names. [PR #1218 · fix(nvim): list :Lsg page names for the whole typed name in blink.cmp](https://github.com/codekiln/logseq-gardener/pull/1218) makes blink.cmp's menu there ask `lsg.pageNames` for the whole typed name and keep the server's order, and in plain Neovim `<Tab>` runs the plugin's `:Lsg` completion. `\p` already starts `:Lsg page ` on that command line.

Options compared:

- **Chosen: a bare `:Lsg page` types `:Lsg page ` on the command line.** The bare command then behaves like `\p`, and one completion path serves LazyVim, plain Neovim and any other setup. The plugin needs no code for Snacks.
- **Close: open a Snacks picker.** A picker lists names before the person types and can preview the page. It needs Snacks, so other setups would still need the prompt, and the picker ranks items with its own matcher unless the plugin turns sorting off. It also needs its own way to create a page whose name matches nothing.
- **Rejected: turn blink.cmp on inside Snacks' input.** Both plugins turn completion off there on purpose, so the plugin would override two other plugins' settings, and blink.cmp's buffer sources would still complete words, not page names.

## Goals / Non-Goals

**Goals:**

- In LazyVim with no configuration, `:Lsg page`, Enter and `Person/Tiago` list `Person/Tiago Forte` first, in the order `lsg.pageNames` returns, and `mise run nvim:lazyvim-check` covers it.
- `:Lsg page` and `\p` behave the same, so a person learns one way to open a page by name.

**Non-Goals:**

- A page picker that lists names before any are typed, with a preview of each page.

## Decisions

- **Feed `:Lsg page ` with `nvim_feedkeys`, mode `n`.** The keys run after the current command returns, as `\p` does. Mode `n` keeps a person's mappings of `:` out of it.
- **Remove the `input()` prompt's completion.** `complete_page`, and the branch of blink.cmp's command-line override that matched `getcmdtype() == "@"`, served only the prompt. Keeping them would leave code with no caller.
- **Test the bare command in the LazyVim check.** `tests/nvim/page_cmdline.lua` from PR #1218 types each case one character at a time and reads blink.cmp's menu. A case that starts with `:Lsg page<CR>` covers the bare command with the same check.

## Risks / Trade-offs

- [A script that runs `:Lsg page` with no name now gets a command line instead of a prompt] → `:Lsg page` with no name only makes sense when a person types the name, and a script can pass the name.
- [The command line shows no `Page:` label] → The command line reads `:Lsg page `, which names what to type, as it does after `\p`.
