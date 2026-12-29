## 1. Paste a video or tweet URL as an embed

- [x] 1.1 Add `tests/nvim/paste_embed.lua`, run by `mise run lsp:nvim-check`, with checks for each kind of URL, `p`, `P`, `.`, a count, undo, a lone `-`, another URL and a linewise register.
- [x] 1.2 Add Logseq's test for a video or tweet URL in `lua/lsg/paste_macro.lua`, and the embed to the Normal-mode `p` and `P` in `lua/lsg/outline.lua`.
- [x] 1.3 Write the embed from the terminal's paste in the `vim.paste` wrapper in `lua/lsg/link.lua`, with a check in `tests/nvim/paste_embed.lua`.

## 2. Document the paste

- [x] 2.1 Update the Paste a URL row of the External Links audit page and its Gaps and plans table.
- [x] 2.2 Add the embed to the key pages for `p` and `P`, the Neovim Cheat Sheet and the lesson that covers links.
- [x] 2.3 Add a journal entry in `logseq-gardener-docs/journals/2026_12_28.md`.
