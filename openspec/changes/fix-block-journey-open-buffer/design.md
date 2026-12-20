## Context

`mise run lsp:journeys` reported that the `((` menu never showed the long journal block `Today the Neovim guide started from the plugin: …` before its text was typed in full. The agent session that filed [Issue #1134 · Block completion misses a long block whose opening words other blocks of the open journal share](https://github.com/codekiln/logseq-gardener/issues/1134) suspected the server's ranking, the punctuation in the typed words, or the journey's comparison.

The journey's own check was wrong. For a block in the journal being typed into, the server writes the block's new id with `additionalTextEdits` and sends no `lsg.writeBlockId` command, and the journey looked only for that command. When the journey ran on a copy of the docs garden whose journal for today held the sampled blocks, every block of that journal failed and every block of another file passed. A server test, and a LazyVim run with v0.0.132 and with the main build, show the block in the menu within its first three words.

## Goals / Non-Goals

**Goals:**

- The journey follows the server's documented behavior for a block of the open buffer.
- A check drives what a person sees: typed keys, blink.cmp's menu and selection, `<CR>`, `gd` and `<C-o>`, with LazyVim's defaults.

**Non-Goals:**

- A fix for a `((` menu in LazyVim that, after `<C-n>` presses, can leave `((id))` in the line with an id that no block holds. `mise run nvim:lazyvim-check` reports it without failing, and [#1277 · A `((` menu in LazyVim can leave `((id))` with an id no block holds after `<C-n>` presses](https://github.com/codekiln/logseq-gardener/issues/1277) tracks the fix.
- A fix for two blocks that look the same in the `((` menu because their text differs only after the sixty characters blink.cmp draws of a label. `mise run nvim:lazyvim-check` reports it without failing, and [#1281 · Two blocks that differ only past about sixty columns draw as the same line in the (( menu](https://github.com/codekiln/logseq-gardener/issues/1281) tracks the fix.

## Decisions

For a block of the journal being typed into, the journey picks the completion item that carries `additionalTextEdits` and whose label, without its trailing "…", begins the block's text. The journey matches the label, not `filterText`, because since [#1215 · fix(completion): list page names as Logseq's `[[` menu does](https://github.com/codekiln/logseq-gardener/pull/1215) every item's `filterText` is the typed text. The journey applies those edits as blink.cmp does, and moves its own line number down by each id line the edits insert above the typed line. For a block of another file, the journey still picks the item whose `lsg.writeBlockId` command names the block.

The LazyVim check writes its own small graph, because other tests count the completion items the shared fixture produces, and a new block there would change those counts. The check runs in a coroutine, because Neovim handles typed keys and blink.cmp's requests only while its main loop runs. When two blocks have the same text, blink.cmp never preselects the second of them, so the check presses `<C-n>` to move to it.

## Risks / Trade-offs

- blink.cmp's matcher and timing differ between machines → before it acts on the menu, the check waits until blink.cmp's list of items stops changing. It fails only on the steps the requirement names: the block in the menu within its first three words, selecting it, `<CR>`, the `id::` line, `gd` and `<C-o>`.
- blink.cmp downloads its prebuilt matcher on first use, and when the download fails it uses its Lua matcher. The check has run only with the prebuilt matcher, so a machine without the download may show a different menu.
