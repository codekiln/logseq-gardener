## Why

In LazyVim, `:Lsg page` with no name opens a prompt that lists no page names, so a person must know the exact name before typing it ([Issue #1220 · Complete page names in the prompt :Lsg page opens in LazyVim](https://github.com/codekiln/logseq-gardener/issues/1220)). LazyVim draws that prompt with Snacks' input, and LazyVim's completion plugin, blink.cmp, does not run inside it. The `:` command line already completes page names, in LazyVim and in plain Neovim, and `\p` already starts `:Lsg page ` there. When the plugin puts a bare `:Lsg page` on that same command line, every setup completes page names the same way, and the plugin needs no code for Snacks. A Snacks picker would show names before the person types, but it works only where Snacks is installed and sorts names its own way; the design's Decisions section weighs it.

## What Changes

- `:Lsg page` with no name types `:Lsg page ` on the command line, as `\p` does, instead of opening a `vim.ui.input` prompt. The command line's completion then lists the server's names for the whole typed name.
- The plugin drops its completion of the `input()` prompt: the `complete_page` function, and the branch of blink.cmp's command-line override that answered that prompt.
- `mise run nvim:lazyvim-check` also runs `:Lsg page` with no name, types `Person/Tiago`, and fails unless blink.cmp's menu lists `Person/Tiago Forte` first.
- The how-to for editing a Logseq graph in Neovim says what a bare `:Lsg page` does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: `:Lsg page` with no name puts `:Lsg page ` on the command line instead of asking in a prompt, the requirement `Complete page names in blink.cmp's command line` covers the `:` command line alone, and the LazyVim check runs the bare command.

## Impact

- `lua/lsg/commands.lua`, `lua/lsg/completion.lua`
- `.mise/tasks/nvim/lazyvim-check`, `tests/nvim/page_cmdline.lua`
- `logseq-gardener-docs/pages/lsg___How To___Edit a Logseq Graph in Neovim.md`
- No server change.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
