## Why

`lsg.addAsset` fails with `File exists` when the same file is added twice in one millisecond, because both copies get the name `<stem>_<ms>_0<extension>`. A person who pastes a file twice quickly sees the error, and the `lsp:nvim-check` step of CI fails at random for the same reason, as [Issue #1901 · Fix the asset copy failing when the same file is pasted twice in one millisecond](https://github.com/codekiln/logseq-gardener/issues/1901) reports.

## What Changes

- When a file in `assets/` already has the copy's name, `lsg.addAsset` raises the count at the end of the name, `_0` to `_1` and on, until it finds a free name, and copies the file there.
- The server still creates each name only when it is free, so two copies at the same moment never write the same file, and an earlier file is never replaced.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the requirement "Copy a file into assets/ as Logseq does" takes the next free name instead of answering with an error when a file already has the copy's name.

## Impact

- `crates/logseq-gardener-lsp/src/features/commands.rs`: `lsg.addAsset` and a unit test with a fixed time.
- No change to the Neovim plugin, to `lsg.assetLink` or to the Neovim checks.
