## Why

In Logseq, `/Number list` turns a block into an item of a numbered list by toggling its `logseq.order-list-type:: number` property. codekiln's encode garden numbers steps this way on pages such as `Logseq/Flashcard`. In Neovim, `lsg lsp` completes Logseq's other `/` commands that change the block, such as `/TODO` and `/Scheduled`, but leaves `/Number list` out, so a person coming from Logseq types the property's long key by hand on the right line. [Issue #935 — Complete Logseq's /Number list command in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/935) scopes this change.

## What Changes

- `textDocument/completion` after a `/` also offers `Number list`, after `Current time`, in Logseq's order.
- On a block without the property, a chosen `Number list` removes the typed `/…` and writes `logseq.order-list-type:: number` after the block's property lines, or after its first line, two spaces past the bullet.
- On a block whose property has the value `number`, the command removes that line. Another value becomes `number`.
- The command is left out on a block whose first line has no text.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention the command.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion of `/Number list`.

## Impact

- `crates/logseq-gardener-sdk/src/index/slash_commands.rs`: the new command and the edit it plans.
- No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`commands-map` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L254-L259)
- [`:editor/toggle-own-number-list` in Logseq 0.10.15's `events.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L950-L960)
- [`insert-property` and `remove-property` in Logseq 0.10.15's `property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L226-L351)
