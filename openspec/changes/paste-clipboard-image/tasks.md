## 1. Server command

- [ ] 1.1 Add the time in milliseconds since the Unix epoch to `crates/logseq-gardener-lsp/src/clock.rs`
- [ ] 1.2 Add `lsg.assetLink` to `crates/logseq-gardener-lsp/src/features/commands.rs`: the Logseq file name, the extension rule, the relative link and the `!` rule, with unit tests for the name and extension rules
- [ ] 1.3 Add `tests/lsp_assets.rs` with the spec's scenarios, matching the milliseconds by pattern

## 2. Neovim plugin

- [ ] 2.1 Add `lua/lsg/clipboard.lua`, following img-clip.nvim's tools and commands, run without a shell
- [ ] 2.2 Add `:Lsg image` to `lua/lsg/commands.lua` and `plugin/lsg.lua`, putting the link after the cursor as one undo step
- [ ] 2.3 Add the `image` action at `<localleader>i` to `lua/lsg/keys.lua` and the default keys
- [ ] 2.4 Update `tests/nvim/defaults.lua` for the new key and subcommand, and add `tests/nvim/paste_image.lua` with a stand-in `wl-paste`, run by `mise run lsp:nvim-check`
- [ ] 2.5 Run `mise run nvim:lazyvim-check` to confirm `\i` meets no LazyVim key

## 3. Docs and credits

- [ ] 3.1 Credit img-clip.nvim in `THIRD_PARTY_NOTICES.md` and in `lua/lsg/clipboard.lua`
- [ ] 3.2 Add the key to the Neovim guide and the cheat sheet in `logseq-gardener-docs/pages/`
- [ ] 3.3 Add a journey or record on the journeys page why the paste is checked by `tests/nvim/paste_image.lua` instead
- [ ] 3.4 Add an entry to the docs journal for the day of the work

## 4. Check

- [ ] 4.1 Run `cargo test`, `mise run lsp:nvim-check`, `openspec validate paste-clipboard-image --strict` and `mise run docs:check`
