## Why

Tab and Shift+Tab move a block with its children one level in or out. The live view in the browser does this in Rust, and Neovim does it in Lua: two copies of the same rules about siblings, parents, folded blocks and Logseq's logical outdenting. A fix to one copy leaves the other behind, so the two editors drift apart. The project's rule for Logseq features says an action that writes to the file belongs in a server command in `lsg lsp`, so every editor makes the same edit ([Issue #2200](https://github.com/codekiln/logseq-gardener/issues/2200)). Neovim can ask the server and still apply the answer itself, so its undo, `.` repeat, counts and completion keep working as they do. The cost is that Tab needs the server to answer: while the server first reads a large garden, Tab waits for it, and the design explains how Neovim handles that.

## What Changes

- Add an `lsg.indentBlocks` server command. Given a document, the cursor's line or a range of lines, and a direction, it answers with the lines to replace and where the cursor goes. It sends no edit itself.
- Make the live view's Tab and Shift+Tab and `lsg.indentBlocks` run the same Rust code.
- Make Neovim's `<Tab>` and `<S-Tab>` in a Logseq graph buffer, in insert, normal and visual mode, apply the answer of `lsg.indentBlocks` in place of their own Lua.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds the `lsg.indentBlocks` command.
- `neovim-plugin`: `<Tab>` and `<S-Tab>` move blocks through `lsg.indentBlocks`, and say why when the server can't answer.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/blocks.rs`: the indent and outdent code becomes one function that takes a range of lines.
- `crates/logseq-gardener-lsp/src/features/commands.rs` and a new `indent_blocks.rs`: the command.
- `lua/lsg/outline.lua`: Tab and Shift+Tab call the server.
- Tests in `tests/` and `tests/nvim/outline.lua`.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
