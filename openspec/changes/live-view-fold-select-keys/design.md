## Context

Logseq 0.10.15 binds both keys in its `editor-global` group, which works while a block is edited and while blocks are selected ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L295-L317)).

- `:editor/toggle-block-children`, `mod+;`, runs `toggle-collapse!` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3586-L3621)). While editing, it reads the edited block's `collapsed?` from the database and runs `expand!` or `collapse!`, which fold only a block with children. On a selection, the first selected block's `collapsed?` decides: folded opens every selected block, open folds every selected block that has children. With neither, it does nothing, unlike `Mod+Up` and `Mod+Down`.
- `:editor/select-block-up` and `:editor/select-block-down`, `alt+up` and `alt+down`, run `select-block-up-down` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1249-L1289)). While editing, it leaves the editor and selects the block. With blocks selected, it adds the shown block above or below, or drops the block added last when the selection grew the other way. `Shift+Up` and `Shift+Down` call the same function, and differ only in the editor, where they first move the text selection until the caret reaches the first or last row.

The live view already has each part: the fold request behind `Mod+Up` and `Mod+Down` (`foldBlocks`, and `send('collapse')` or `send('expand')` in the editor), `closedInFile` for the fold the file holds, and `extend` for `Shift+Up` and `Shift+Down` on a selection.

## Goals / Non-Goals

**Goals:**

- `Mod+;` toggles the fold of the edited block or the selected blocks, as Logseq does, in one edit and one undo step in Neovim.
- `Alt+Up` and `Alt+Down` select from the editor, and grow or shrink a selection.
- The palette lists the three commands under Logseq's names.

**Non-Goals:**

- `Mod+;` with nothing edited or selected: Logseq does nothing, so the view does nothing.
- `Alt+Up` and `Alt+Down` with nothing selected and no editor: Logseq does nothing.
- A server change: both keys reuse requests the view already sends.

## Decisions

### `Mod+;` reuses the fold keys' checks and request

In the editor, `Mod+;` decides from the editor's text, as `Mod+Up` and `Mod+Down` already do: a `collapsed::` line means folded, so it sends `expand`; otherwise, when the block has children, it sends `collapse`. The text typed so far goes with the fold in one edit, and the editor opens again on the block, as for `Mod+Up`.

On a selection, the first selected block's fold in the file, `closedInFile`, decides. Folded opens the selected blocks the file folds; open folds the selected blocks that have children and are open. Both go through `foldBlocks`, one request, and the selection stays, as it does for `Mod+Up`. Filtering out the blocks that already have the wanted fold gives the file Logseq writes, with fewer lines to change.

Alternative: decide each block on its own fold. Logseq uses the first block's, so a mixed selection ends all folded or all open, which is what a person pressing one key twice expects.

The key matches `event.key === ';'` or `event.code === 'Semicolon'`, so a layout that puts `;` elsewhere still works.

### `Alt+Up` and `Alt+Down` reuse Escape and `extend`

In the editor, the key sends the text and selects the block once the edit settles, as Escape does, whatever row the caret is on. On a selection, the key calls `extend`, the function `Shift+Up` and `Shift+Down` call. The key is Option on macOS and Alt elsewhere, as Logseq binds `alt` on both.

### The palette lists them where Logseq's keys work

"Toggle expand/collapse" (`editor/toggle-block-children`) and "Select block above" and "Select block below" (`editor/select-block-up`, `editor/select-block-down`) appear in the editor's and the selection's palette, not the page's, since the keys do nothing there. The palette runs them by sending the key, as for its other commands.

## Risks / Trade-offs

- [macOS moves the caret to the paragraph's start or end on Option+Up or Option+Down in a text field] → In the live view's editor the key selects the block instead, as in Logseq. The caret keys without Option still move the caret.
- [Sibling workers add keys to the same handlers and palette list] → The change adds lines beside the existing fold and selection keys and leaves the rest alone, so a merge only has to keep both sides.
