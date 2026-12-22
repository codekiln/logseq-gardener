## Context

The plugin already finds Logseq blocks in Lua: `Tab`, `Shift-Tab`, `Alt-j` and `Alt-k` in `lua/lsg/outline.lua` read each block's first line and indent, skip `- ` lines inside code fences, and take a block's children as every later line until a block at the same or a lower level. LazyVim installs mini.ai, which maps `a` and `i` in operator-pending and visual mode and reads the next key as the object's name. The link text object `ar` and `ir`, from [Issue #1296 · Select, copy and act on the Logseq link under the cursor in normal mode](https://github.com/codekiln/logseq-gardener/issues/1296), already sits beside it.

## Goals / Non-Goals

**Goals:**

- Vim's own operators act on a block with its children, or on the block alone, as whole lines.
- A delete leaves an outline in which each block is at most one level below the block before it.
- The letters clash with nothing in Vim, LazyVim or mini.ai, and have a mnemonic.

**Non-Goals:**

- A server command. The outline is plain text, and the Lua helpers already read it the way the indent and move keys do.
- Growing a visual selection when `aO` is typed again, as `ap` does. A count covers the common case of several sibling blocks.

## Decisions

### The text object is `O`, for outline

Vim's own text objects take `w`, `W`, `s`, `p`, `b`, `B`, `t` and the brackets and quotes. LazyVim's mini.ai adds `o` for a block of code, `f`, `c`, `t`, `d`, `e`, `g`, `i`, `u` and `U`, mini.ai's built-ins add `a`, `b`, `q` and `?`, and its `an`, `in`, `al` and `il` take `n` and `l`. mini.ai also treats every punctuation character as "the text between two of these", so `a-` for the bullet is taken too. `B` and `b` would be the obvious letters for block, and Vim and mini.ai use both. Capital `O` is free, reads as **O**utline block, and sits next to LazyVim's lowercase `o` for a code block, which helps a person who knows `ao` remember it.

Alternatives considered: `h`, `k`, `x` and other free lowercase letters, which have no mnemonic for a block; `-`, which mini.ai's punctuation object takes.

### `aO` is the block with its children, `iO` the block alone

Logseq's selected block always takes its children, so `a`, around, takes the larger piece and matches Logseq. `i`, inside, takes the block's own lines, as `ip` takes a paragraph without the blank lines around it. Both are linewise, so `p` pastes whole blocks and `>` indents them. Blank lines after a block stay out, as the move keys leave them.

### `diO` lifts the children into the block's place

Deleting a block's own lines would leave its children two levels below the block before them when that block is the parent. lsg schedules a change right after the delete that removes one level of indent from each line of the children, joined to the delete's undo step, so one `u` restores both. lsg checks that the first child's line is where it expects before changing anything, so a delete that didn't run changes nothing. `ciO` leaves the children in place, because the new text takes the block's place at its level.

## Risks / Trade-offs

- [The fix-up after `diO` runs on the next turn of Neovim's event loop] → It runs before any key the person types next, and `tests/nvim/block_object.lua` checks `diO`, its undo and `.`.
- [`O` needs Shift] → The mnemonic and the pairing with `o` are worth the extra key; `block_inside` and `block_around` in `keys` change it.

## Open Questions

None.
