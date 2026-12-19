## Why

`:Lsg page` promises names that complete the text typed so far, and lsg ranks them well. In LazyVim the menu asks for less. Its completion plugin, blink.cmp, asks a command to complete only the text before the word under the cursor, such as `Person/` for `Person/Tiago`, then filters that answer itself without asking again ([Issue #1217](https://github.com/codekiln/logseq-gardener/issues/1217)). lsg returns at most 100 names, so in a namespace of hundreds of pages the wanted name is missing: codekiln saw `Amitav Ghosh` for `Person/Tiago`. The plugin can answer for blink.cmp's command-line source on `:Lsg page`, asking the server for the whole typed name each keystroke and keeping its order. Raising the limit would let blink.cmp's matcher rank names against Logseq's order; a picker would change the command for every editor to fix one plugin's menu. The design's Context compares these.

## What Changes

- `lazy.lua`'s optional blink.cmp spec overrides the command-line source's completion request. On a line that holds `:Lsg page` and a name, or in the prompt `:Lsg page` opens with no name, the plugin asks `lsg.pageNames` for the whole name typed so far, lists the answer in the server's order, and marks the list incomplete so blink.cmp asks again on the next keystroke. Every other command line goes to blink.cmp's own source.
- `mise run nvim:lazyvim-check` types `:Lsg page Person/Tiago`, `\p` followed by `Person/Tiago`, `Tiago`, and `person/tiago f` in a Logseq graph with more than 100 names under `Person/`, and fails unless the menu lists `Person/Tiago Forte` first.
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
