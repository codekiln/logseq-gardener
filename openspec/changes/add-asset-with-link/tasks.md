## 1. Server

- [ ] 1.1 Add `lsg.addAsset` to `commands.rs`: check the source, copy it into `assets/` with create-new under the name `pasted_file_name` gives, remove a partial copy, answer as `lsg.assetLink` does, and list the command in `executeCommandProvider`
- [ ] 1.2 Test `lsg.addAsset` in `tests/lsp_assets.rs`: a PDF into a journal of a garden with no `assets/`, an `.xlsx` with a space, and a missing file, a folder and a relative path refused with no new file

## 2. Plugin

- [ ] 2.1 Add `:Lsg asset [path]` to `lua/lsg/commands.lua`, with file-name completion, `~` expansion, `\ ` spaces, the link put after the cursor, and `:Lsg asset ` typed when no path is given
- [ ] 2.2 Add the `asset` key at `<localleader>U` to `lua/lsg/keys.lua` and `lua/lsg/init.lua`, with its which-key description
- [ ] 2.3 Add a dropped file in `lua/lsg/link.lua`'s `vim.paste` wrapper: Normal mode, one line, an absolute path, `~/` path or `file://` URI of an existing regular file, crediting img-clip.nvim
- [ ] 2.4 Test `:Lsg asset`, `\U`, a pasted path, a pasted `file://` URI with `%20`, and an Insert-mode paste in a Neovim test run by `mise run lsp:nvim-check`

## 3. Docs

- [ ] 3.1 Set the Assets audit row to Works with its Learn it link, and delete its gap row
- [ ] 3.2 Add `\U` and `:Lsg asset` to lesson 07, after `\i`, checking the Feedback Ledger and `book-style.md`
- [ ] 3.3 Add `\U` to the Neovim Cheat Sheet and `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, and write `lsg/Keymap/Backslash-Shift-u`
- [ ] 3.4 Add the docs journal entry
- [ ] 3.5 Try `:Lsg asset`, `\U` and a pasted path with `mise run nvim:try` on a copy of a real garden
