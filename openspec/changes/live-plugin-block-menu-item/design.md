**Decision:** A live plugin adds a block menu item with `host.registerBlockContextMenuItem(label, callback)`. The live host module keeps the items in a list beside the `/` commands, and `live.js` appends their labels to the block menu after Collapse all, where Logseq 0.10.15's `block-context-menu-content` draws them. Choosing one closes the menu and calls the callback with `{ block }`, the name `host.block` gives the right-clicked block, the same argument `registerSlashCommand` passes. The callback gets no `uuid` field: a block without `id::` has none, and `host.edit`, `host.text` and the property calls all take the name.

## Context

[Issue #2331](https://github.com/codekiln/logseq-gardener/issues/2331) (PR [#2349](https://github.com/codekiln/logseq-gardener/pull/2349)) drew the block menu on a right-click of a bullet. `live.js` builds it from `menuItems(kind)`, one list of `{ label, key, run }`, and its comment already reserves the end of the block menu for plugins. A right-click with the block editor open saves the editor's text first, so the menu always acts on the saved block, which `selection[0]` holds.

[Issue #2243](https://github.com/codekiln/logseq-gardener/issues/2243) added `registerSlashCommand`: the live module `host.mjs` keeps `{ label, run, state }` entries, the SDK's `host.mjs` passes each plugin's state and drops the plugin's entries when its `setup` throws, and `window.logseqGardenerLiveHost` lets `live.js` list and run them.

Logseq 0.10.15 draws the plugins' items after Collapse all with no line before them, and before the developer items ([`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L274-L281)). Choosing one runs `exec-plugin-simple-command!` with the block's uuid, which calls the plugin's action with `{ uuid }`. Its selection menu, `custom-context-menu-content`, has no plugin items.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's `registerBlockContextMenuItem` call ports by renaming `uuid` to `block` in its action.
- The plugin's items appear where Logseq draws them and act on the block that was right-clicked.

**Non-Goals:**

- Plugin items in the selection menu, which Logseq doesn't have.
- Logseq's `registerBlockContextMenuItem` options, such as `registerPageMenuItem` and `registerHighlightContextMenuItem`. They belong to menus the live view doesn't draw.
- A published site: it draws no block menu.

## Decisions

### Share the `/` command's registry shape

`host.mjs` gets `menuItem(state, label, callback)`, which validates as `command` does and keeps its own list, `menuItems`. `window.logseqGardenerLiveHost` gains `menuItems()`, the labels, and `runMenuItem(index, label, element)`, which checks the label at that index still matches, names the block with `host.block(element)` and calls the callback through `host.call`, so a thrown error or a rejected promise is logged under the plugin's id. The SDK host adds `registerBlockContextMenuItem` next to `registerSlashCommand` and puts its remover in the same `state.commands` set, so a failed `setup` drops both.

Alternative considered: one list for both kinds with a `type` field, as Logseq's `:plugin/simple-commands` keeps them. Rejected: two short lists keep the `/` menu's index, which `lsg lsp` echoes back, unchanged, and keep this change apart from the palette work in [Issue #2335](https://github.com/codekiln/logseq-gardener/issues/2335) in the same file.

### The menu reads the labels when it opens

`menuItems('block')` appends one item per plugin label, each running `runMenuItem` with its index and the selected block's element. Reading the labels when the menu opens means an item a plugin removed while the menu was closed never shows, and the index and label check covers one removed while the menu is open.

### No `uuid` in the callback's argument

Logseq's action receives `{ uuid }`, and every Logseq block has one. In `lsg` a block has a uuid only when its file holds `id::`, and the name `{ uuid, line, version }` already carries it when it does. Writing an `id::` into the file just to pass it would change the reader's file for a plugin that may never read it. `lsg/Ref/Plugin-Host-API` records the difference.

### Logseq parity rule

The menu decides no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The sibling change for the palette, [Issue #2335](https://github.com/codekiln/logseq-gardener/issues/2335), modifies the same published Host API requirement.] → Whichever change syncs second keeps both names in the requirement's list of members a published host leaves out.
- [A plugin item shares the menu's keyboard and focus handling with the built-in items.] → It is drawn by the same code, so it needs none of its own.

## Migration Plan

No migration. The host API stays at version `1`; a plugin that doesn't call the new member works as before.
