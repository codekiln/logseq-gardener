## Context

[Issue #1223 · Make starting a task in Neovim as quick as Logseq's /TODO and Ctrl+Enter](https://github.com/codekiln/logseq-gardener/issues/1223) offers three sketches: a key that cycles the task marker in insert mode, a description of `\t` that a search for "todo" finds, and a check that `/t` offers `TODO` first. It asks whether `/todo` works in LazyVim at all.

LazyVim's `<leader>sk` opens Snacks' keymap picker. The picker lists a key when the letters of the search appear in order in the key's mode, its keys, the command it runs and its description, with other letters allowed between them. For `\t` that text is `:Lsg task<cr>` and `Next task state`, which has no letter `o`, so a search for "task" lists the key and a search for "todo" does not.

`/todo` already works in LazyVim, so [Issue #925 · Complete Logseq's / commands that change the block](https://github.com/codekiln/logseq-gardener/issues/925) needs no new bug report. On 2026-12-19 we typed `/todo`, and then `/t`, on the empty bullet of a new page in the LazyVim profile that `mise run nvim:lazyvim-check` builds. Both times blink.cmp listed `TODO` first, and accepting it wrote `- TODO `.

## Goals / Non-Goals

**Goals:**

- A search for "todo" or "task" in LazyVim's keymap picker finds `\t`.
- `mise run nvim:lazyvim-check` fails when `/todo` or `/t` stops listing `TODO` first or stops writing `- TODO `.

**Non-Goals:**

- A key that moves a block to its next task state while typing, as Logseq's `mod+enter` does. In insert mode, `/t` and Enter already write `TODO`, and `/doing` and `/done` write the later markers, with no new key to learn. A single key would save a keystroke or two each time.

## Decisions

The description is `Next task state (TODO/LATER, DOING/NOW, DONE)`, one fixed string that is true in both of Logseq's workflows. It keeps "task", the mnemonic of `t`, and adds the markers a person names a task by, so a search for "todo" finds the key. A graph on Logseq's default `:now` workflow cycles through `LATER`, `NOW` and `DONE`, and a graph that sets `:preferred-workflow :todo`, as codekiln's gardens do, cycles through `TODO`, `DOING` and `DONE`. `lsg`'s defaults serve people on Logseq's defaults as well as codekiln, so the description names both cycles rather than only codekiln's.

A description built from the graph's `:preferred-workflow` would name only the markers the key writes. The plugin would have to read `logseq/config.edn` before it sets the key, and in a `:now` graph the description would hold `LATER` and no "todo", so a search for "todo" would miss the key there.

A description that names only Logseq's action, such as `Toggle TODO`, drops "task", the word that `t` and `:Lsg task` use.

The check opens the picker with `Snacks.picker.keymaps({ pattern = … })`, which is what `<leader>sk` calls, and reads its matched items, so a change in how Snacks matches shows up in the check.

## Risks / Trade-offs

- [Snacks changes the text it matches] → the check runs the picker itself and fails when `\t` drops out of the results.
