## Context

Neovim opens the new line for `o` and Enter right below the cursor, so `o` on the first line of a block followed by `id:: 1234` puts the new block between those two lines, and `id:: 1234` becomes the new block's property. lsg sets only how that line starts and how far it is indented: it writes the `- ` through Neovim's `comments` option and, since [Issue #1224 · o and Enter on a block with children make the new block the parent of those children](https://github.com/codekiln/logseq-gardener/issues/1224), sets the indent through `indentexpr`. Neovim locks the buffer's text while `indentexpr` runs, so `indentexpr` cannot move the line.

Logseq 0.10.15 edits a block as one unit. When a person starts editing a block, Logseq takes the built-in properties such as `id` and `collapsed` out of the text in the editor ([block.cljs#L2198-L2210](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2198-L2210), [property.cljs#L68-L79](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/property.cljs#L68-L79)). Enter splits the editor's text at the cursor ([editor.cljs#L487-L511](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L487-L511)), and saving writes the built-in properties back onto the old block ([editor.cljs#L298-L320](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L298-L320)). So Enter at the end of a block's text never moves `id::` or `collapsed::` to the new block.

## Goals / Non-Goals

**Goals:**

- `o` on any line of a block, and Enter at the end of its first line, open the new block after the block's last line, at the level the `indentexpr` from Issue #1224 would give.
- Enter inside a line still splits the block, and Enter at the end of a later line still adds a line to the block.
- blink.cmp keeps Enter for accepting a completion.

**Non-Goals:**

- `O`. It opens a line above the cursor, so it never lands among the block's lines below its first line.
- Making `.` repeat the new `o`. See Risks.

## Decisions

### Map `o` and Enter to open the new block after the block's last line

The mappings run only when the cursor's block has lines below its first line. They move the cursor to the block's last line with `<Cmd>call cursor()`, open a line with Neovim's own `o` or Enter, clear the indent Neovim copied from that line with `<C-u>`, and write the bullet at the new block's indent. Everywhere else they return Neovim's own key, so the `indentexpr` from Issue #1224 still sets the level there.

The [design for Issue #1224](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-12-19-open-block-as-first-child/design.md) rejected these mappings because a mapping of `o` loses its count and its `.` repeat, and because blink.cmp maps Enter. The new mappings keep the count and work under blink.cmp:

- The mapping passes the count to `o`, so `2o` opens two blocks after the properties.
- blink.cmp sets its keys on InsertEnter and runs the buffer's own Enter when it has no completion to accept, as it already does for lsg's Tab. `tests/nvim/lazyvim.lua` checks Enter inside LazyVim.

The mappings lose the `.` repeat on a block with properties, which gives up that design's goal that `.` repeats `o` with its text. Risks says what a person does instead.

Alternatives considered:

- Move the line from an `indentexpr` with `vim.schedule`. The move would run after the keys already typed, so in a macro or a fast paste it would move the wrong line, and it would add a separate undo step.
- Write the new line with `nvim_buf_set_lines` and `:startinsert`. `u` would then undo the text and the new line in two steps; the mapping keeps one.

### Keep `tags::` and every other line below a block's first line on the old block

lsg keeps all of a block's lines below its first line on the old block, including `tags::` and the other properties Logseq shows in its editor. Logseq's Enter at the end of a block's first line moves those visible properties to the new block, because Enter splits the editor's text at the cursor and those lines sit after the cursor. In a Neovim buffer, `tags::` looks like `id::`, and a person pressing Enter at the end of the first line means to start a new block below the whole block. A person who wants to split a block can still press Enter inside a line.

## Risks / Trade-offs

- [`.` after the new `o` repeats Neovim's own `o` with the typed text, so on another block with properties it opens the new block above them.] → Press `o` again on that block. [Issue #1245 · Make . repeat the o that opens a block after its properties](https://github.com/codekiln/logseq-gardener/issues/1245) tracks a fix through `operatorfunc` and `g@l`, which needs no repeat plugin.
- [When a block's last line has no indent, `<C-u>` has no indent to clear and would join the new line to that line.] → The mappings send Neovim's own key on such a block, and whenever `autoindent` is off, so there `o` opens the new block above the properties, as before this change. Logseq indents every line of a block after its first, so a file Logseq wrote has no such block.
