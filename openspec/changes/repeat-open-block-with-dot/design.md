## Context

lsg maps `o` in a Logseq graph buffer. On a block with lines under its first line, such as `id::`, the mapping moves the cursor to the block's last line, runs Neovim's own `o`, and writes the bullet at the new block's level, as [the design of #1243](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-12-19-keep-properties-on-new-block/design.md) describes. Neovim's `.` repeats the last change from its redo buffer. A change typed through a mapping is recorded as the keys Neovim ran, so the redo buffer holds `o` and the typed text but not the move, which the mapping made with `<Cmd>`.

Ways to make `.` repeat a mapping:

- [vim-repeat](https://github.com/tpope/vim-repeat) maps `.` itself and replays a key sequence the mapping registers. lsg would need a dependency that LazyVim does not install.
- Neovim's `:h :map-operator` makes a mapping repeatable by setting `operatorfunc` and running `g@` with a motion. `.` then repeats `g@` with that motion and calls the function again. This needs no plugin. It applies to a change that ends in insert mode only if the function can replay what the person typed.
- Write the new lines with `nvim_buf_set_lines` and skip insert mode on repeat only. This is the same as the second way, without a function Neovim calls.

The function can replay the typed text: the `.` register holds the text of the last insert, as Neovim's own `.` uses it.

## Goals / Non-Goals

**Goals:**

- `.` after `o` opens a block where `o` would on the block under the cursor: after the properties on a block with properties, and with Neovim's own `o` elsewhere.
- Keep what #1243's tests cover: a count, one undo step, `<C-d>` after `o`, macros, and blink.cmp's Enter.
- Fix `o` with a count on a block with properties and a child, which put the second block one tab deeper.

**Non-Goals:**

- `.` after the insert-mode Enter mapping. `.` repeats the insert that Enter was typed in, which starts with `A` or `i`, so Neovim's own repeat already applies.
- A repeat plugin. lsg works in LazyVim with nothing added, per [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md).

## Decisions

### After `o`, set the redo buffer to `g@l` with lsg's `operatorfunc`

The `o` mapping keeps opening the first block interactively, with Neovim's own `o`, so the person types into it as before. When insert mode ends, lsg reads the text typed after the bullet from the `.` register and runs `:normal! g@l` with `operatorfunc` set to `require'lsg.outline'.repeat_open` while a flag tells that function to do nothing. The redo buffer then holds `g@l`. On `.`, Neovim runs `g@l`, which calls `repeat_open`; it opens the count of blocks with the stored text, as `o` would on the cursor's block, and sets the redo buffer to `g@l` again, because its own `:normal! o` replaced it.

lsg sets the redo buffer from a `<Cmd>` key fed to the front of the input when a `ModeChanged` autocommand sees insert mode end. In a macro, that key runs before the macro's next key, so a `.` inside a macro repeats the new `o`. Setting the redo buffer inside the `ModeChanged` autocommand did not work in a headless check with Neovim 0.12: `.` still repeated the plain `o`, so Neovim writes the redo buffer for `o` after the autocommand returns. The fed key is not recorded into a macro register.

Alternatives considered:

- vim-repeat. See Context.
- Map `.`. It would take over `.` for every change, not only `o`.

### Open the blocks of a count with lsg's own `o`

With a count, the mapping opens the first block and lsg opens the others when insert mode ends, each with `undojoin | normal! o` and the typed text, so `u` removes them all at once. Neovim's own count repeats every key typed in insert mode, including the `<C-u>` and the indent that wrote the first block's bullet; on a block with a child, the second block's line already holds the indent and a `- ` that `<C-u>` does not clear, so the second block went one tab deeper. On a block with no lines under its first line, the mapping passes the count to Neovim's own `o`, which works there.

## Risks / Trade-offs

- [`.` sets `operatorfunc`, a global option.] → Every plugin that uses `g@` sets `operatorfunc` before it runs `g@`, so lsg's value affects only the `.` after lsg's `o`.
- [`g@l` sets the `[` and `]` marks to one character of the new block.] → Neovim's own `o` sets them to the inserted text. A person who uses `` `[ `` right after `o` lands on the new block's first character, not its start of text.
- [`.` on a blank line does nothing, because the `l` motion fails there.] → A blank line is in no block, so `o` there is Neovim's own `o`, and a person moves to a block before pressing `.`.
