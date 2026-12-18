## Context

Each fix is small and only changes the plugin's Lua. The page case is mirrored by the existing `:Lsg page`, which opens a new page with `-`. The Snippets case mirrors the existing Path-source requirement.

## Goals / Non-Goals

**Goals:** a new page or journal accepts typing and Enter as an outline; Enter at the end of a block starts a block.

**Non-Goals:** changing blink.cmp's preselect or Enter key for other file types; changing what the server writes for a journal template; the Buffer source.

## Decisions

- Seed `-`, not `- `. Logseq writes an empty block as `-`, and the docs and checks for `:Lsg page` already say `-`. The first character typed after a lone `-` at the end of a line gets a space in front of it, through `InsertCharPre`, so `A` and `a` work and no trailing space is saved by accident. `InsertEnter` cannot do this: Neovim keeps the insert position it chose before the autocommand ran.
- Seed in the `FileType` handler that already attaches the outline editing, for the `pages/` folder only, deferred with `vim.schedule` so the buffer is ready. `:Lsg journal` seeds from the server's answer instead, because the server may write a template into the same buffer a moment later and a seeded `-` would make that edit's text version stale. The answer says `exists` and `template`.
- Disable the Snippets source with the same `enabled` function pattern as the Path source, in `lua/lsg/completion.lua`, switched by `hide_snippets_source`. The server's snippet-format items come through the LSP source and stay.

## Risks / Trade-offs

- A learner who wants a Markdown snippet in a graph no longer gets one. The option turns it back on.
- A seeded buffer is modified, so `:q` asks to save. `:Lsg page` already does this.

## Open Questions

None.
