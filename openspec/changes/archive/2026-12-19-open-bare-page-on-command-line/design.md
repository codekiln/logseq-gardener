## Context

In LazyVim, the prompt that a bare `:Lsg page` opens lists no page names, because Snacks and blink.cmp each turn completion off in it. `:Lsg page` asks for the name with `vim.ui.input`, and LazyVim sets `vim.ui.input` to Snacks' input, a one-line window whose buffer has `buftype=prompt`. In [snacks.nvim commit c3c86b1f](https://github.com/folke/snacks.nvim/blob/c3c86b1f/lua/snacks/input.lua), that window sets `completion = false` for blink.cmp, and its `<Tab>` calls `getcompletion()` on the last space-separated word only, so `<Tab>` on `Person/Tiago F` completes `F` alone. blink.cmp v1.10.2 also turns itself off in any `buftype=prompt` buffer ([config/init.lua](https://github.com/Saghen/blink.cmp/blob/78336bc8/lua/blink/cmp/config/init.lua#L144)).

The `:` command line does complete page names. [PR #1218 · fix(nvim): list :Lsg page names for the whole typed name in blink.cmp](https://github.com/codekiln/logseq-gardener/pull/1218) makes blink.cmp's menu there ask `lsg.pageNames` for the whole typed name and keep the server's order, and in plain Neovim `<Tab>` runs the plugin's `:Lsg` completion. `\p` already starts `:Lsg page ` on that command line.

## Goals / Non-Goals

**Goals:**

- In LazyVim with no configuration, after a person types `:Lsg page`, presses Enter and types `Person/Tiago`, blink.cmp's menu lists `Person/Tiago Forte` first, in the order `lsg.pageNames` returns, and `mise run nvim:lazyvim-check` covers it.
- `:Lsg page` and `\p` behave the same, so a person learns one way to open a page by name.

**Non-Goals:**

- A page picker that lists names before any are typed, with a preview of each page.

## Decisions

- **Put a bare `:Lsg page` on the command line, which already completes page names.** The bare command then behaves like `\p`, and one completion path serves LazyVim, plain Neovim and any other setup, with no plugin code for Snacks. A Snacks picker would list names before the person types and preview each page, but it works only where Snacks is installed, ranks names with its own matcher unless the plugin turns sorting off, and needs its own way to create a page whose name matches nothing. Turning blink.cmp on inside Snacks' input would override Snacks' `completion = false` and blink.cmp's own check that turns it off in `buftype=prompt` buffers, both set on purpose by each plugin's authors, and blink.cmp would still offer words from the buffer there instead of page names.
- **Type `:Lsg page ` with `nvim_feedkeys` in mode `n`, as `\p` does.** Neovim types the keys after `:Lsg page` returns. In mode `n`, the `:` the plugin types opens Neovim's command line even when a person has mapped `:` to something else.
- **Remove the `input()` prompt's completion.** `complete_page`, and the branch of blink.cmp's command-line override that matched `getcmdtype() == "@"`, served only the prompt. Keeping them would leave code with no caller.
- **Test the bare command in the LazyVim check.** `tests/nvim/page_cmdline.lua` from PR #1218 types each case one character at a time and reads blink.cmp's menu. A case that starts with `:Lsg page<CR>` covers the bare command with the same check. Headless Neovim has no UI, so LazyVim leaves `vim.ui.input` as Neovim's own there, and the check never opens Snacks' input; the case still covers the fix, because the bare command no longer calls `vim.ui.input`.

## Risks / Trade-offs

- [A script that runs `:Lsg page` with no name now gets a command line instead of a prompt] → `:Lsg page` with no name only makes sense when a person types the name, and a script can pass the name.
- [The command line shows no `Page:` label] → The command line reads `:Lsg page `, which names what to type, as it does after `\p`.
