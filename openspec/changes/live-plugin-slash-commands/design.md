**Decision:** A live plugin adds a `/` command with `host.registerSlashCommand(label, callback)`. The browser sends the labels of the registered commands with each `/_lsg/live/complete` request, and in a `/` context `lsg lsp` ranks them with the matcher its own `/` commands use and appends the matches after its own items, each carrying the index of its label and the span of the typed `/` text. Picking one removes that span, saves the block's text through the editor's ordinary save, closes the editor, and once the page shows the saved text, calls the callback with `{ block }`, the name `host.block` gives the edited block.

## Context

The block editor's `/` menu ([Issue #2240](https://github.com/codekiln/logseq-gardener/issues/2240), PR [#2259](https://github.com/codekiln/logseq-gardener/pull/2259)) asks `/_lsg/live/complete` at the caret. `lsg lsp` decides whether a `/` context starts there, ranks its commands against the typed text with `ranked` in the SDK's `block_commands.rs`, and answers with items. A `/` inside a URL gets no context and the menu stays closed.

The live plugin host's module, `crates/logseq-gardener-lsp/src/features/live/host.mjs`, adds `edit`, `insert`, `remove` and `text` to the host object, and exposes `window.logseqGardenerLiveHost` to `live.js`, the view's script. The SDK's `host.mjs` builds one host object per plugin with that plugin's state, and calls plugin code through `call`, which logs a thrown error under the plugin's id.

Logseq 0.10.15 turns a callback given to `registerSlashCommand` into three editor steps: clear the typed `/` text, restore the cursor, and call the plugin with the edited block's uuid ([`LSPlugin.user.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L286-L299), [`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L499-L500)). Logseq's menu searches the plugin commands together with its own.

## Goals / Non-Goals

**Goals:**

- A plugin author who wrote a callback slash command for Logseq writes the same command for `lsg`.
- The typed text filters a plugin's commands as it filters `lsg`'s own, and the menu opens only where `lsg`'s own menu would.
- The callback receives a block name that `host.edit`, `host.insert` and `host.text` accept without settling as `stale`.

**Non-Goals:**

- Logseq's list of editor steps, the other form `registerSlashCommand` takes. It needs an interpreter for Logseq's steps in the browser; a callback with `host.edit` covers what the steps do.
- Plugin commands in Neovim's `/` completion. The plugins run in the browser, and Neovim has no host to call them.
- Plugin commands in the `<` menu, which Logseq keeps to its own block commands.
- A published site: it has no block editor.

## Decisions

### `lsg lsp` ranks the plugins' labels

The browser sends `plugins`, the labels in registration order, with each completion request. In a `/` context, `lsg lsp` ranks them with the same `ranked` function, exposed from the SDK, and appends an item for each match: `{ label, plugin, from, to }`, where `plugin` is the label's index and `from` and `to` are the typed `/` text's span in the editor's text, in UTF-16 code units.

Alternative considered: the browser filters the labels itself. Rejected: the browser would need its own copy of the fuzzy matcher, which would drift from Neovim's, and the browser would have to repeat the server's decision of where a `/` context starts, such as in a URL. Sending a few labels with each request costs little.

### Save, close, then call

Picking a plugin item removes `from..to` from the editor's text and runs the editor's ordinary save, the one leaving the block runs. The editor closes, as the issue asks, instead of staying open as Logseq's does: the callback's edits go to Neovim's buffer, and an open editor holding older text would overwrite them on its next save. Once the save lands and the page shows its version, `live.js` finds the block at the line the answer names and asks the host module to call the callback with `{ block: host.block(element) }`. When the text did not change, such as `/wea` typed into a block and removed again, nothing is sent and the block's name is from the current version.

Alternative considered: call the callback with the editor still open and let `host.edit` write into the editor. Rejected: two writers of one block, the editor and the plugin, would need a merge the live view doesn't have.

### Registration lives in the host module, keyed by plugin

The SDK's `host.mjs` adds `registerSlashCommand` to the live host object through the live module, passing the plugin's state, so the callback runs through `call` and a thrown error is logged under the plugin's id. The live module keeps one list of `{ label, run, state }`, where `run` calls the callback and gives `live.js` the labels and a function that runs one by index. The registry is cleared when the reader leaves the page, and a plugin whose `setup` throws loses its commands with its regions. The SDK host grows by one line, inside its size budget.

### Logseq parity rule

The commands decide no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The menu's labels can change between the request and the pick, if a plugin removes a command.] → The item carries the index from the request, and the browser checks that the label at that index still matches before it runs the command; otherwise picking does nothing.
- [Sibling changes in the same `live.js` editor code, such as [Issue #2268](https://github.com/codekiln/logseq-gardener/issues/2268).] → The change stays in the completion menu's request and pick, the editor's menu callback, and an optional last argument to `send`, so merges stay small.

## Migration Plan

No migration. The host API stays at version `1`; a plugin that doesn't call the new member works as before.
