## Why

In LazyVim, typing `:Lsg page Person/Tiago` should put `Person/Tiago Forte` at the top of the menu, and today the menu shows `Amitav Ghosh` instead ([Issue #1217 · LazyVim's :Lsg page menu shows names starting with A when I type Person/Tiago](https://github.com/codekiln/logseq-gardener/issues/1217)). LazyVim's completion plugin, blink.cmp, asks lsg to complete only `Person/`, the text before the word under the cursor, and then filters lsg's answer itself as the person types. lsg returns at most 100 names, so in a namespace of hundreds of pages `Person/Tiago Forte` never reaches blink.cmp. The plugin will answer blink.cmp itself on `:Lsg page`, asking lsg for the whole typed name on each keystroke and keeping lsg's order. The design's Context compares this with raising the limit and with opening a picker.

## What Changes

- `lazy.lua`'s optional blink.cmp spec overrides the command-line source's completion request. The plugin answers that request itself on `:Lsg page` followed by a name, and in the Neovim `input()` prompt that `:Lsg page` opens when no name follows it and no plugin such as Snacks has replaced `vim.ui.input`. There the plugin asks `lsg.pageNames` for the whole name typed so far, lists the answer in the server's order, and marks the list incomplete so blink.cmp asks again on the next keystroke. Every other command line goes to blink.cmp's own source.
- `mise run nvim:lazyvim-check` works in a Logseq graph with more than 100 names under `Person/`. It types `:Lsg page Person/Tiago`, `:Lsg page Tiago` and `:Lsg page person/tiago f`, presses `\p` and types `Person/Tiago`, and fails unless the menu lists `Person/Tiago Forte` first each time.
- `mise run nvim:lazyvim-check` reads `lazy.lua` afresh each run. lazy.nvim kept the plugin's `lazy.lua` in a cache that the CI cache carries between runs, so the check tested an old copy.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds a requirement for completing `:Lsg page` names in blink.cmp's command line, and extends the LazyVim check to cover it.

## Impact

- `lazy.lua`, `lua/lsg/completion.lua`
- `.mise/tasks/nvim/lazyvim-check`, `tests/nvim/page_cmdline.lua`
- No server change. Neovim's own `<Tab>` completion already passes the whole name.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
