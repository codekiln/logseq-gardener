## Context

lsg starts a new block through Neovim's comment leaders, and since [Issue #1224](https://github.com/codekiln/logseq-gardener/issues/1224) an `indentexpr` sets its level. Neither can move the new line: Neovim opens it right below the cursor, and `indentexpr` runs while Neovim forbids changes to the text. On a block whose first line is followed by its own lines, such as `id:: 1234`, `o` on the first line therefore puts the new block between the block's first line and its properties, and the properties become the new block's.

Logseq 0.10.15 edits a block as one unit. When a person starts editing a block, Logseq takes the built-in properties such as `id` and `collapsed` out of the text in the editor ([block.cljs#L2198-L2210](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2198-L2210), [property.cljs#L68-L79](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/property.cljs#L68-L79)). Enter splits the editor's text at the cursor ([editor.cljs#L487-L511](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L487-L511)), and saving writes the built-in properties back onto the old block ([editor.cljs#L298-L320](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L298-L320)). So Enter at the end of a block's text never moves `id::` or `collapsed::` to the new block.

## Goals / Non-Goals

**Goals:**

- `o` on any line of a block, and Enter at the end of its first line, open the new block after the block's own lines, at the level the `indentexpr` from #1224 would give.
- Enter inside a line still splits the block, and Enter at the end of a later line still adds a line to the block.
- blink.cmp keeps Enter for accepting a completion.

**Non-Goals:**

- `O`. It opens a line above the cursor, so it never lands inside a block's own lines from the block's first line.
- Making `.` repeat the new `o`. See Risks.

## Decisions

### Map `o` and insert-mode Enter, and keep the `indentexpr`

The mappings run only when the cursor's block has lines below its first line. They move the cursor to the block's last own line with `<Cmd>call cursor()`, open a line with Neovim's own `o` or Enter, clear the indent Neovim copied from that line with `<C-u>`, and write the bullet at the new block's indent. Everywhere else they return Neovim's own key, so the `indentexpr` from #1224 still sets the level there.

The #1224 design rejected these mappings because a mapping of `o` loses counts and `.`, and because blink.cmp maps Enter. Both concerns have answers here:

- The mapping passes the count to `o`, so `2o` opens two blocks after the properties.
- blink.cmp sets its keys on InsertEnter and runs the buffer's own Enter when it has no completion to accept, as it already does for lsg's Tab. `tests/nvim/lazyvim.lua` checks Enter inside LazyVim.

Alternatives considered:

- Move the line from an `indentexpr` with `vim.schedule`. The move would run after the keys already typed, so in a macro or a fast paste it would move the wrong line, and it would add a separate undo step.
- Write the new line with `nvim_buf_set_lines` and `:startinsert`. `u` would then undo the text and the new line in two steps; the mapping keeps one.

### Keep every own line on the old block

lsg keeps all of a block's lines below its first line on the old block, not only the properties Logseq hides. In Logseq, Enter at the end of a block's text moves the visible properties, such as `tags::`, to the new block, because they sit in the editor's text. In a Neovim buffer, every own line looks the same, and a person pressing Enter at the end of the first line means to start a new block, not to hand the block's other lines to it. A person who wants to split a block can still press Enter inside a line.

## Risks / Trade-offs

- [`.` after the new `o` repeats Neovim's own `o` with the typed text, so on another block with properties it opens the new block above them.] → Press `o` again on that block. A fix would need a repeat mapping, which LazyVim does not ship.
- [A block line with no indent below the first line leaves `<C-u>` nothing to clear, and `<C-u>` would join the lines.] → The mappings fall back to Neovim's key when the last own line has no indent or `autoindent` is off. Logseq always indents a block's later lines.
