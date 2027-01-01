## Context

The live view keeps a block selection in the browser, a list of the outline's block elements in page order ([Issue #2272](https://github.com/codekiln/logseq-gardener/issues/2272)). Its keys, Backspace, Tab, the move keys, `Mod+C`, `Mod+X`, `Mod+Enter` and Enter, each read that list, so they work on any selection. `shownBlocks()` already lists the blocks a person can see, skipping the blocks inside a collapsed block, for Shift+Up, Shift+Down and Shift+click.

Logseq 0.10.15 binds `:editor/select-all-blocks` to `mod+shift+a` in the `global-prevent-default` group, so it works while editing a block, with blocks selected and with nothing selected ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L343-L344)). `select-all-blocks!` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3683-L3694)) leaves the editor and selects:

- while editing, every `.ls-block` element in the edited block's container, which Logseq draws without the children of a collapsed block;
- otherwise, `all-blocks-with-level` with `:collapse? true`, which leaves out the children of a collapsed block.

Either way Logseq selects every shown block of the page, children included, and no block hidden inside a collapsed one.

## Goals / Non-Goals

**Goals:**

- `Mod+Shift+A` selects every shown block of the page's own outline, from the block editor and from outside every text field.
- The existing selection keys then act on the whole page.

**Non-Goals:**

- Selecting blocks inside an embed, a block reference or a query result, which the selection doesn't hold.
- A server change: the selection lives in the browser.

## Decisions

### Select `shownBlocks()`, the list Shift+click already uses

The key sets the selection to `shownBlocks()`. A collapsed block is selected and its hidden children are not, as Logseq's `:collapse? true` leaves them out. Each key that acts on the selection then acts on the collapsed block with its children, as it does for a Shift+click range today.

Alternative: select every block, hidden children included. Logseq doesn't, and the person would act on blocks they can't see.

### From the block editor, send the text first, as Escape does

In the block editor the key sends the editor's text, closes the editor, and once the edit settles selects every shown block, as Logseq's `exit-editing-and-set-selected-blocks!` saves the block before it selects. The blocks are found again after the redraw, since a landed edit can replace the elements.

### The document's key handler takes the key with or without a selection

The document's selection keys run only while something is selected. `Mod+Shift+A` also runs with nothing selected, as in Logseq, so it is checked before that guard. Inside another text field, such as a plugin's input, the browser keeps the key.

## Risks / Trade-offs

- [A browser binds `Mod+Shift+A` itself, such as Chrome's tab search on macOS] → The page calls `preventDefault`, as Logseq does. A browser that takes the key before the page sees it keeps it, and Shift+click still selects a range.
- [A page with no blocks] → The selection stays empty and nothing happens.
