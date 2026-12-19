## Context

When `o`, `O` or Enter opens a line under a block that has children, Neovim writes the new block at the block's own level, so Logseq reads the children as the new block's children. lsg starts each new block through Neovim's comment leaders (`comments` holds `b:-`, and `formatoptions` holds `r` and `o`), and Neovim gives the new line the current line's indent without looking at the lines below.

Logseq 0.10.15 decides in `outliner-insert-block!`: a new block is a sibling only when the block has no children or is collapsed; otherwise it is the first child ([editor.cljs#L428-L453](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L428-L453)). Enter at the end of a block and Enter inside a block both go through it ([editor.cljs#L487-L511](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L487-L511)).

## Goals / Non-Goals

**Goals:**

- A new block opened between a block and its first child becomes the first child, from `o`, `O` and Enter.
- Vim's own keys keep working: `.` repeats `o` with its text, `<C-d>` outdents the new block, and blink.cmp keeps Enter.

**Non-Goals:**

- A block whose first line is followed by property or continuation lines. `o` on its first line still opens the new block before those lines; [Issue #1225 · o and Enter on a block's first line put the new block above the block's properties](https://github.com/codekiln/logseq-gardener/issues/1225) tracks it.
- A key that indents a block without its children. Logseq has none, and Vim's `>>` in normal mode and `<C-t>` in insert mode already move one line.

## Decisions

### Set the indent of a new line with `indentexpr`

Neovim calls `indentexpr` when `o`, `O` or Enter opens a line, after it writes the comment leader, when `indentkeys` holds `o` and `O`. lsg sets `indentkeys` to `o,O` and an `indentexpr` that returns the first child's indent when the new line sits between a block and a deeper block, and `-1`, which keeps the indent Neovim chose, otherwise.

Alternatives considered:

- Map `o` and insert-mode `<CR>`. A mapping of `o` breaks `.` and counts unless it rebuilds them, and blink.cmp and other plugins map insert-mode `<CR>`.
- Re-indent in a `TextChangedI` autocommand. It runs on every change, so it would undo `<C-d>` on the new block.

### Act only on the line Neovim has just opened

`=` also calls `indentexpr`, in operator-pending mode. The function returns `-1` in that mode, and otherwise changes only a bare bullet under the cursor, so `=` leaves existing blocks as they are. A test runs `=` over an empty block with children to check it.

### Put a new block after a closed fold at the folded block's level

`o` on a closed fold opens the line after the fold, and Neovim copies the indent of the fold's last line, a child's indent. When the line above the new one is in a closed fold, the function returns the indent of the fold's first line, the folded block, as Logseq inserts after a collapsed block.

## Risks / Trade-offs

- [When another plugin opens a line and leaves a bare `-` under the cursor, lsg indents that line the way it indents a line that `o` opens.] → That is where Logseq would put a new block.
- [`indentexpr` replaces any value another plugin set for Markdown.] → Neovim's Markdown runtime and LazyVim set none for Markdown, and lsg sets it only in a Logseq graph buffer.
