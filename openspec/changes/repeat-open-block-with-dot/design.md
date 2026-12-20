## Context

Neovim's `.` repeats lsg's `o` without the step that keeps a block's properties on that block. On a block with lines under its first line, such as `id::`, lsg's `o` mapping moves the cursor to the block's last line with `<Cmd>`, runs Neovim's own `o`, and writes the bullet at the new block's level, as the design of [#1243 · o and Enter open the new block below a block's properties](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-12-19-keep-properties-on-new-block/design.md) describes. `.` repeats the last change from Neovim's redo buffer, and for a change typed through a mapping the redo buffer holds only the keys Neovim ran: `o` and the typed text. The move that the mapping made with `<Cmd>` is missing, so `.` on another block with properties opens the new block above them.

Ways to make `.` repeat a mapping:

- [vim-repeat](https://github.com/tpope/vim-repeat) maps `.` itself and replays a key sequence the mapping registers. lsg would need a dependency that LazyVim does not install.
- Neovim's `:h :map-operator` makes a mapping repeatable by setting `operatorfunc` and running `g@` with a motion. `.` then repeats `g@` with that motion and calls the function again. This needs no plugin. It applies to a change that ends in insert mode only if the function can replay what the person typed.

The function can replay the typed text: the `.` register holds the text of the last insert, as Neovim's own `.` uses it.

## Goals / Non-Goals

**Goals:**

- `.` after `o` opens a block where `o` would on the block under the cursor: after the properties on a block with properties, and with Neovim's own `o` elsewhere.
- Keep what the tests from [#1243 · o and Enter open the new block below a block's properties](https://github.com/codekiln/logseq-gardener/pull/1243) cover: a count, one undo step, `<C-d>` after `o`, macros, and blink.cmp's Enter.
- Fix `o` with a count on a block with properties and a child, which put the second block one tab deeper.

**Non-Goals:**

- `.` after the insert-mode Enter mapping. `.` repeats the insert that Enter was typed in, which starts with `A` or `i`, so Neovim's own repeat already applies.
- A repeat plugin. lsg works in LazyVim with nothing added, per [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md).

## Decisions

### Make `.` after `o` run lsg's `o` again, through `operatorfunc` and `g@l`

After `o`, lsg leaves `g@l` in the redo buffer, so `.` calls lsg's `repeat_open` function in place of Neovim's plain `o`. The `o` mapping still opens the first block with Neovim's own `o`, and the person types into it as before. When insert mode ends, lsg reads the text typed after the bullet from the `.` register. It empties the variable `repeat_state`, sets `operatorfunc` to `require'lsg.outline'.repeat_open`, runs `:normal! g@l`, and then stores the count and the text in `repeat_state`. `repeat_open` opens blocks only when `repeat_state` holds a count and text, so the `g@l` that lsg runs here opens nothing and only sets what `.` repeats. On `.`, Neovim runs `g@l` again, and `repeat_open` opens the count of blocks in `repeat_state`, each with its text, where `o` would on the cursor's block. `repeat_open` then runs `g@l` once more, because the `:normal! o` that `repeat_open` ran replaced the redo buffer.

lsg has to wait for Neovim to record `o` in the redo buffer before lsg can replace it with `g@l`. Neovim records `o` after lsg's `ModeChanged` autocommand returns, and overwrites anything the autocommand put in the redo buffer. So the autocommand puts a `<Cmd>` key at the front of Neovim's input. That key runs before any key the person types after Escape. It calls lsg's `finish_open` function, which sets the redo buffer to `g@l`. A headless check with Neovim 0.12 showed the need: when the autocommand set the redo buffer itself, `.` still repeated the plain `o`. Inside a macro, the fed key runs before the macro's next key and Neovim does not record it in the macro register, so a `.` later in the macro repeats lsg's `o`.

Alternatives considered:

- vim-repeat, which lsg would need as a dependency that LazyVim does not install.
- Map `.`. It would take over `.` for every change, not only `o`.

### For `o` with a count, lsg writes the second and later blocks at the first block's level

With a count, the mapping opens the first block and lsg opens the others when insert mode ends, each with `undojoin | normal! o` and the typed text, so `u` removes them all at once. Before this change, `2o` on a block with properties and a child put the second block one tab too deep. Neovim's own count replays every key typed in insert mode, including the `<C-u>` and the indent that wrote the first block's bullet. On the second block's line, Neovim's `o` has already written an indent and `- `, which the replayed `<C-u>` does not clear, so the replayed indent lands on top of them. On a block with no lines under its first line, the mapping passes the count to Neovim's own `o`, which works there.

## Risks / Trade-offs

- [lsg sets `operatorfunc`, a global option, after each `o` and each `.` that repeats it.] → Every plugin that uses `g@` sets `operatorfunc` before it runs `g@`, so lsg's value matters only to the `.` that repeats lsg's `o`.
- [After `o` and after `.`, lsg's `g@l` moves the `[` and `]` marks to the last character typed in the new block.] → Neovim's own `o` sets `[` to the start of the new line and `]` to the end of the typed text. A person who types `` `[ `` right after `o` lands on the last character of the new block instead of at the start of its line.
- [`.` on a blank line does nothing, because the `l` motion fails there.] → A blank line is in no block, so `o` there is Neovim's own `o`, and a person moves to a block before pressing `.`.
