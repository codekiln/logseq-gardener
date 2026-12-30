## Why

codekiln saw letters typed after `[[AI/` never appear, and a block cursor on the window's first row, in [Issue #1638 · Find why typed letters never appeared and the cursor jumped to the first screen row in the [[ menu](https://github.com/codekiln/logseq-gardener/issues/1638). Two sessions of careful tries in LazyVim on logseq-encode-garden couldn't reproduce it. The explanation that fits best is that Neovim's main loop stopped, for example at a held Press ENTER prompt while its memory grew, but nothing recorded what Neovim was doing at the time. The next time it happens, the plugin should leave that evidence.

## What Changes

- While a person types in a page of a Logseq graph, the plugin notices when Neovim's main loop stops for a second or more, and writes a line to `lsg-stalls.log` in Neovim's log folder with the time, how long the loop stopped, the mode Neovim was in, and Neovim's memory.
- The first stall of two seconds or more in a session shows one warning that names `:checkhealth lsg`.
- `:checkhealth lsg` lists the stalls of the running session, or says there were none.
- A new `stall_log` option, on by default, turns all of this off when set to `false`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds the requirement to record main-loop stalls while typing, and adds the stalls to the health check requirement.

## Impact

- New `lua/lsg/stall.lua`; `lua/lsg/init.lua` gains the `stall_log` option and starts the watch; `lua/lsg/health.lua` reports the stalls.
- New test `tests/nvim/stall.lua`, run by `mise run lsp:nvim-check`.
- No change to `lsg` itself or to any key or `:Lsg` command.
