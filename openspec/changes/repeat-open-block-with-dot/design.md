## Context

lsg maps `o` in a Logseq graph buffer. On a block with lines under its first line, such as `id::`, the mapping moves the cursor to the block's last line, runs Neovim's own `o`, and writes the bullet at the new block's level, as the design of [#1243 · o and Enter open the new block below a block's properties](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-12-19-keep-properties-on-new-block/design.md) describes. Neovim's `.` repeats the last change from its redo buffer. A change typed through a mapping is recorded as the keys Neovim ran, so the redo buffer holds `o` and the typed text but not the move, which the mapping made with `<Cmd>`.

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

### After `o`, set the redo buffer to `g@l` with lsg's `operatorfunc`

After `o`, lsg leaves `g@l` in the redo buffer, so `.` calls lsg's `repeat_open` function in place of Neovim's plain `o`. The `o` mapping still opens the first block with Neovim's own `o`, and the person types into it as before. When insert mode ends, lsg reads the text typed after the bullet from the `.` register, sets `operatorfunc` to `require'lsg.outline'.repeat_open`, and runs `:normal! g@l`. During that run `repeat_state` is nil, so `repeat_open` returns without opening a block. On `.`, Neovim runs `g@l` again, and `repeat_open` opens the stored count of blocks with the stored text where `o` would on the cursor's block. `repeat_open` then runs `g@l` once more, because the `:normal! o` that `repeat_open` ran replaced the redo buffer.

Neovim writes the redo buffer for `o` only after the `ModeChanged` autocommand returns, so lsg sets the redo buffer one step later: the autocommand feeds a `<Cmd>` key to the front of Neovim's input, and that key runs `finish_open` before any key typed after Escape. A headless check with Neovim 0.12 showed the need: when the autocommand set the redo buffer itself, `.` still repeated the plain `o`. Inside a macro, the fed key runs before the macro's next key and Neovim does not record it in the macro register, so a `.` later in the macro repeats lsg's `o`.

Alternatives considered:

- vim-repeat, which lsg would need as a dependency that LazyVim does not install.
- Map `.`. It would take over `.` for every change, not only `o`.

### With a count, lsg opens each block after the first

With a count, the mapping opens the first block and lsg opens the others when insert mode ends, each with `undojoin | normal! o` and the typed text, so `u` removes them all at once. Before this change, `2o` on a block with properties and a child put the second block one tab too deep. Neovim's own count replays every key typed in insert mode, including the `<C-u>` and the indent that wrote the first block's bullet. On the second block's line, Neovim's `o` has already written an indent and `- `, which the replayed `<C-u>` does not clear, so the replayed indent lands on top of them. On a block with no lines under its first line, the mapping passes the count to Neovim's own `o`, which works there.

## Risks / Trade-offs

- [lsg sets `operatorfunc`, a global option, after each `o` and each `.` that repeats it.] → Every plugin that uses `g@` sets `operatorfunc` before it runs `g@`, so lsg's value matters only to the `.` that repeats lsg's `o`.
- [`g@l` sets the `[` and `]` marks to one character of the new block.] → Neovim's own `o` sets them to the inserted text. A person who uses `` `[ `` right after `o` lands on the new block's first character, not its start of text.
- [`.` on a blank line does nothing, because the `l` motion fails there.] → A blank line is in no block, so `o` there is Neovim's own `o`, and a person moves to a block before pressing `.`.
