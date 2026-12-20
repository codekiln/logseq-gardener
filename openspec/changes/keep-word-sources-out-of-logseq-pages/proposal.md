## Why

When a reader types in a Logseq page with another file open beside it, such as a lesson of the LazyVim Logseq book, LazyVim's completion menu fills with words from both windows. Enter then accepts a word where the reader meant to start a new block, and after `[[` the words crowd out the page names. Logseq 0.10.15 opens a menu only for `/`, `<`, `::`, `#`, `[[` and `((`, never for a plain word ([editor.cljs#L1875-L1935](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1875-L1935), [editor.cljs#L1605-L1610](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1605-L1610)). The Enter problem is filed as [Issue #1387 · Lesson 05: Enter accepts a completion instead of starting a block when the lesson is open beside the journal](https://github.com/codekiln/logseq-gardener/issues/1387), and the words that crowd out page names after `[[` as [Issue #1194 · `[[` completion lists buffer words and no page names after \jj on a small graph](https://github.com/codekiln/logseq-gardener/issues/1194).

## What Changes

- In a Markdown page of a Logseq graph, the plugin turns off blink.cmp's Buffer source and the other blink.cmp sources that list plain words: ripgrep, dictionary, word list and spelling sources.
- A new option, `hide_word_sources`, is on by default. Setting it to `false` keeps every source in Logseq pages.
- Files of another type under the graph, and Markdown outside a graph, keep every source.

## Capabilities

### New Capabilities

### Modified Capabilities

- `neovim-plugin`: adds a requirement that keeps word sources out of a Logseq graph buffer, beside the existing requirements for the Path and Snippets sources.

## Impact

- `lazy.lua` gains an optional blink.cmp spec whose `opts` function wraps each word source's `enabled` setting.
- `lua/lsg/completion.lua` gains the list of modules that list plain words, and `hide_word_sources()`, a function that keeps each of those sources off in a Markdown page of a Logseq graph. `lua/lsg/init.lua` adds the `hide_word_sources` option.
- `tests/nvim/lazyvim.lua` types into today's journal with a Markdown file of words open beside it.
