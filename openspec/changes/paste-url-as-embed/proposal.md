## Why

In Logseq, pasting a YouTube or other video URL writes `{{video url}}`, and pasting a Twitter or X URL writes `{{twitter url}}`, so the page plays the video or shows the tweet. In Neovim with `lsg`, `p` puts the bare URL, so the page shows a plain link in Logseq and on the published site, and a `{{youtube-timestamp …}}` after it has no video to play. [Issue #1353 · Paste a video or tweet URL as an embed, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1353) tracks the gap, which the External Links page of the Logseq Desktop audit found.

## What Changes

- In a Logseq graph buffer, putting or pasting a video URL writes `{{video url}}`, and a Twitter or X URL `{{twitter url}}`, as Logseq 0.10.15 does. Every other URL and text goes in as before.
- The rule covers both ways a LazyVim user pastes: `p` and `P` in Normal mode, which LazyVim's `clipboard=unnamedplus` makes a paste from the system clipboard, and the terminal's paste key, such as `Cmd-V` on macOS, which reaches Neovim through `vim.paste`.
- No new key or setting. The terminal's paste follows the `paste_link` option that [PR #1628 · put a URL over selected text to make a link](https://github.com/codekiln/logseq-gardener/pull/1628) adds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for pasting a video or tweet URL as an embed.

## Impact

- `lua/lsg/paste_macro.lua`: Logseq's test for a video or tweet URL and the embed it writes.
- `lua/lsg/outline.lua`: the Normal-mode `p` and `P` the plugin already sets in a graph buffer.
- `lua/lsg/link.lua`: the `vim.paste` wrapper from PR #1628.
- `tests/nvim/paste_embed.lua` and `.mise/tasks/lsp/nvim-check`: checks for each case.
- `logseq-gardener-docs`: the External Links audit page, the key pages for `p` and `P`, the Neovim Cheat Sheet, the lesson that covers links, and a journal entry.
