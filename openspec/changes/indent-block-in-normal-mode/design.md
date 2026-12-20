## Context

Logseq 0.10.15 indents and outdents a block with Tab and Shift+Tab both while a person edits the block and after Escape leaves the block selected: `keydown-tab-handler` handles both `state/editing?` and `state/selection?` ([editor.cljs#L2834-L2847](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2834-L2847)). A selected block is the Logseq state closest to Neovim's normal mode. lsg already makes the same move in insert and visual mode with `indent_outdent_block` in `lua/lsg/outline.lua`, which moves a block with its children one level in or out, as Logseq's `indent-outdent-blocks` does.

In normal mode, Neovim reads `<Tab>` as `<C-i>`, jump forward in the jumplist (`:h CTRL-I`). Neovim keeps the two apart only when the terminal sends them as different keys and both keys are mapped. At startup Neovim asks the terminal to do that, through the kitty keyboard protocol or xterm's modifyOtherKeys mode 2 (`:h tui-csiu`). `:h CTRL-I` adds "Except in tmux", linking [tmux/tmux#2705](https://github.com/tmux/tmux/issues/2705), but `man tmux` for tmux 3.8a says that with `extended-keys on` a program in the pane can request modifyOtherKeys mode 2, the mode Neovim requests. LazyVim maps no normal-mode `<Tab>` or `<S-Tab>` by default; its `ai.sidekick` extra maps normal-mode `<Tab>` to jump to or apply sidekick.nvim's next edit suggestion, and falls back to `<Tab>`.

## Goals / Non-Goals

**Goals:**

- `<Tab>` and `<S-Tab>` in normal mode move the cursor's block with its children, so a person who presses Escape and then Tab out of Logseq habit indents the block, per [the goals for work on lsg](https://github.com/codekiln/logseq-gardener/blob/main/.rulesync/rules/goals.md).
- Keep `<C-i>` as jump forward wherever Neovim can tell it from `<Tab>`, and keep the jump forward on a line that is in no block.
- A count repeats the move, one `u` undoes it, and `.` repeats it on another block.

**Non-Goals:**

- Change `>>` and `<<`.
- Give jump forward a second key for a terminal that sends `<C-i>` as `<Tab>`. Neovim receives the same key for both there, so inside an outline `<C-i>` indents the block, as `<Tab>` does, and `<C-o>` still jumps back.

## Decisions

### Normal-mode `<Tab>` and `<S-Tab>` call `indent_outdent_block`

The normal-mode keys run the same function as the insert-mode and visual-mode keys, so a block moves the same way in every mode. Indenting a block under a collapsed block expands that block and removes its `collapsed:: true` line, as Logseq does. When the graph's `logseq/config.edn` sets `:editor/logical-outdenting? true`, an outdented block moves after its parent's other children, as Logseq does with that setting. A count calls the function that many times, joined into one undo step with `undojoin`. Where the function moves nothing, because the line is in a code fence or above the first block, `<Tab>` runs Neovim's own `<Tab>` with the count, and `<S-Tab>` does nothing, as Neovim's own `<S-Tab>` does in normal mode.

### `.` repeats the move through `operatorfunc` and `g@l`

lsg already makes `.` repeat `o` this way, as the design of [Pull request #1262 · Make . repeat the o that opens a block after its properties](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-12-19-repeat-open-block-with-dot/design.md) describes: after the move, lsg sets `operatorfunc` to `repeat_indent_outdent` and runs `g@l` with nothing to repeat, then stores the direction and count. `.` runs `g@l` again, and `repeat_indent_outdent` moves the block under the cursor. No repeat plugin is needed, per [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md).

Alternative considered: vim-repeat, which LazyVim does not install.

### Map `<C-i>` to Neovim's jump forward

`:h CTRL-I` says Neovim keeps `<C-i>` and `<Tab>` apart only when the terminal sends them as different keys and both keys have a mapping. With a `<Tab>` mapping alone, `<C-i>` runs it too. So lsg maps normal-mode `<C-i>` to Neovim's own jump forward, with `noremap`, in a Logseq graph buffer. In a terminal that sends the keys apart, such as Ghostty or kitty, and inside tmux with `extended-keys on`, `<C-o>` and `<C-i>` keep walking the jumplist. In a terminal that sends both as the same key, `<C-i>` indents the block, and on a line outside every block it still jumps forward. The how-to page says so and names the tmux setting.

Alternatives considered:

- Leave normal-mode `<Tab>` unmapped and pick another key, such as `<A-l>` and `<A-h>`. A Logseq user would have to learn a key Logseq does not have, which defeats the request.
- Map `<Tab>` only when Neovim can tell it from `<C-i>`. Neovim cannot report what the terminal sends, so lsg cannot detect this.

### Normal-mode `<Tab>` jumps to or applies a sidekick.nvim edit suggestion before it moves a block

In a Logseq graph buffer, lsg's `<Tab>` mapping runs in place of the normal-mode `<Tab>` that LazyVim's `ai.sidekick` extra maps for every buffer. So when `sidekick.nes` is loaded and has a suggestion, lsg's `<Tab>` jumps to it or applies it, as the extra does, and moves the block only when there is none. Insert-mode `<Tab>` works the same way: it jumps to an active snippet's next field before it moves a block. lsg checks `package.loaded`, so the check costs nothing without sidekick.nvim.

### Keep `>>` and `<<` as Neovim's one-line shift

`>` and `<` are operators that take any motion, such as `>j` or `>ip`. Changing only `>>` would make `>>` and `>j` move different things. A person still needs a one-line shift for a line in a code block or a property line, and `<Tab>` already moves a block in every mode.

## Risks / Trade-offs

- [In a terminal that sends `<C-i>` as `<Tab>`, `<C-i>` indents the block] → The how-to page names the terminals and the tmux setting that keep `<C-i>`, and `<C-i>` still jumps forward on a line in no block.
- [Like lsg's `.` after `o`, the `g@l` that sets up `.` moves the `[` and `]` marks to the cursor] → `[` and `]` jump to the cursor instead of to the first and last moved line, so that `.` repeats the move without a repeat plugin.
- [The first block under its parent has only its parent above it, so `<Tab>` leaves the outline as it is] → Logseq's Tab leaves that block where it is too. `indent_outdent_block` reports success on that block, so lsg's `<Tab>` stops there and the cursor stays on the block.
