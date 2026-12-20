## 1. Option

- [x] 1.1 Add `strikethrough = true` to `M.defaults` in `lua/lsg/init.lua` with a comment
- [x] 1.2 With `strikethrough = false`, define `@lsp.mod.deprecated.markdown` as an empty group with `default = true` in `lua/lsg/display.lua`, and again after each `ColorScheme` event

## 2. Tests

- [x] 2.1 Check in `tests/nvim/defaults.lua` that a `DONE` block's first line is struck through
- [x] 2.2 Check in `tests/nvim/options.lua` that with `strikethrough = false` it is not, and that Rust's deprecated tokens keep the line
- [x] 2.3 Pass `strikethrough = false` to the options run in `mise run lsp:nvim-check`

## 3. Documentation

- [x] 3.1 Document `strikethrough` in `lsg/How To/Edit a Logseq Graph in Neovim`
- [x] 3.2 Add a journal entry for the day
