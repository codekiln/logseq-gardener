## 1. Plugin

- [x] 1.1 Add `lua/lsg/files.lua` with `open`, `reveal` and `copy_path`, each finding the page's file, or the journal under the cursor in the Journals view, and warning `No file found` without one
- [x] 1.2 Add `:Lsg open`, `:Lsg open folder` and `:Lsg path` to `lua/lsg/commands.lua`, with completion for `folder`
- [x] 1.3 Add the `open_file`, `open_folder` and `path` actions to `lua/lsg/keys.lua` and their keys `\o`, `\O` and `\yf` to `lua/lsg/init.lua`
- [x] 1.4 Add a test for the three actions to the plugin's headless tests

## 2. Docs

- [x] 2.1 Document the commands and keys in `doc/lsg.txt`, with mnemonics
- [x] 2.2 Update the Keyboard Shortcuts audit row to Works with a Learn it link, and delete its Gaps and plans row
- [x] 2.3 Add the keys to the Neovim cheat sheet
- [x] 2.4 Add a journal entry for 2026-12-29

## 3. Try and verify

- [x] 3.1 Build with `mise run build:release` and try each key with `mise run nvim:try --garden` on logseq-encode-garden
- [x] 3.2 Run `mise run docs:check`, the plugin tests and `openspec validate --strict`
