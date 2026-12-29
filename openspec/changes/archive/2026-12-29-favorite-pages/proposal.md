## Why

Logseq Desktop 0.10.15 lists the pages in `:favorites` in `logseq/config.edn` in its left sidebar, and `mod+shift+f` adds the page you are on to that list or removes it ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L202-L227), [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L493-L494), [`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L312-L350)). In Neovim with `lsg`, only the browser preview from `\v` shows the favorites, and nothing adds or removes one, so a person who keeps favorites in Logseq can't reach them or change them from Neovim. [Issue #1733 · List favorite pages and add or remove this page, as Logseq's Favorites and mod+shift+f do](https://github.com/codekiln/logseq-gardener/issues/1733) tracks the gap.

## What Changes

- `lsg lsp` answers a new command, `lsg.favorites`, with the favorites the left sidebar would list, and whether the current page is one of them.
- `lsg lsp` answers a new command, `lsg.toggleFavorite`, which adds the page to `:favorites` or takes it out, as Logseq's `toggle-favorite!` does, and sends the edit of `logseq/config.edn` to the editor.
- The Neovim plugin adds `:Lsg favorites`, on `\F`, a picker of the favorites whose first row adds or removes the page you are on, and `:Lsg favorites toggle`, which does that without the picker. The plugin saves `logseq/config.edn` after the edit, as Logseq saves it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds the `lsg.favorites` and `lsg.toggleFavorite` commands.
- `neovim-plugin`: adds `:Lsg favorites` and its keys.

## Impact

- `crates/logseq-gardener-sdk`: reads where `:favorites` sits in `logseq/config.edn`, lists the favorites that name a page, and plans the edit that adds or removes one.
- `crates/logseq-gardener-lsp`: the two commands.
- `lua/lsg`: the command, the keys, help in `doc/lsg.txt`.
- Docs: the Keyboard Shortcuts audit row, the How-To on editing a graph, the Neovim cheat sheet and a keymap page.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
