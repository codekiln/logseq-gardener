## Context

Issue #1134 reported that the journey step "the menu shows the block before its text is typed in full" failed for the long journal block `Today the Neovim guide started from the plugin: …`. The report suspected the server's ranking, the punctuation in the typed words, or the journey's comparison.

The server is not at fault. A scratch copy of the docs garden whose journal for today holds the sampled blocks made 18 of 59 blocks fail, all of them blocks of that journal, and a block of any other file pass. A server test and a LazyVim run on a synthetic graph, with v0.0.132 and with the main build, show the block in the menu after two or three words. The server answers a block of the open buffer with `additionalTextEdits` and no command, and the journey matched only items with the `lsg.writeBlockId` command.

## Goals / Non-Goals

**Goals:**

- The journey follows the server's documented behavior for a block of the open buffer.
- A check drives what a person sees: typed keys, blink.cmp's menu and selection, `<CR>`, `gd` and `<C-o>`, with LazyVim's defaults.

**Non-Goals:**

- A fix for the menu closing on a second `<C-n>`. The check reports it, and an issue can propose the fix.
- A fix for blocks that look the same in the first sixty columns of the menu.

## Decisions

The journey matches the open-buffer item by its `filterText` and its `additionalTextEdits`, applies the additional edits as blink.cmp does, and moves its line number down by the id lines inserted above it. Matching the command stays for blocks of other files.

The LazyVim check writes its own graph, so it does not change the fixture whose item counts other tests assert. It runs in a coroutine, because typed keys and blink.cmp's requests need Neovim's main loop. It selects with `<C-n>` only when the block is not preselected, which happens for two blocks with the same text.

## Risks / Trade-offs

- blink.cmp's matcher and timing differ between machines → the check waits for the menu and settles before it acts, and fails only on steps a person depends on.
- The check needs the plugins `nvim:lazyvim-check` already installs, and blink.cmp's prebuilt matcher, which it downloads on first use; blink.cmp falls back to its Lua matcher.
