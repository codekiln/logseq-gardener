## 1. Plugin

- [x] 1.1 Add `hide_word_sources` to the plugin's defaults, and `words_enabled()` and `hide_word_sources()` to `lua/lsg/completion.lua`
- [x] 1.2 Add an optional blink.cmp spec to `lazy.lua` that wraps each word source's `enabled` setting

## 2. Checks

- [x] 2.1 Type into today's journal in `tests/nvim/lazyvim.lua` with a Markdown file of words beside it, and check that Enter starts a block and `[[Rec` lists only the server's names

## 3. Docs

- [x] 3.1 Describe `hide_word_sources` on `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`
- [x] 3.2 Add the day's journal entry
