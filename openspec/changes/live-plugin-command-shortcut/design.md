**Decision:** A live plugin binds a key with no palette entry through `host.registerCommandShortcut(keybinding, callback, opts)`. The host registers it as a palette command marked as not listed, as Logseq registers it with `palette: false`, so the key checks, the modes, the run from the editor, the selection or the page, and the removal all stay the palette command's. The palette leaves the command out. A shortcut whose every key the host refuses registers nothing, since it could never run.

## Context

`host.registerCommandPalette` ([Issue #2335](https://github.com/codekiln/logseq-gardener/issues/2335)) keeps each plugin command in the live host module, `crates/logseq-gardener-lsp/src/features/live/host.mjs`, with its id `plugin.<plugin id>/<key>`, its keys, its mode and a `run` function. `live.js` merges those commands into the palette's list and runs one from its key with a capture-phase listener.

Logseq 0.10.15's `registerCommandShortcut` turns a string `keybinding` into `{ mode: 'global', binding }`, makes the command's key `opts.key`, or `$shortcut$` plus the binding in snake case, and calls the same `registerSimpleCommand` the palette call uses, with `palette: false` ([`LSPlugin.user.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L164-L191)). With `palette?` false, `register_plugin_simple_command` binds the key to the action and skips the palette ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L349-L382)). The snake case comes from the `snake-case` package: the binding split at each run of characters other than letters and digits and at each lower-to-upper case change, lower-cased and joined with `_`, so `mod+shift+w` becomes `mod_shift_w`.

## Goals / Non-Goals

**Goals:**

- A plugin author who wrote `registerCommandShortcut` for Logseq writes the same call for `lsg`, and the key runs the callback.
- A shortcut's key obeys every rule a palette command's key obeys, so it never takes a key from the live view or another plugin.

**Non-Goals:**

- Key sequences such as `g n`, for the reason the palette call refuses them: the site reads `t` and `g` as the start of its own sequences.
- `opts.desc` and `opts.extras`. Logseq stores them on the command; nothing in the live view shows them.

## Decisions

### One list of plugin commands, with a flag for the palette

`palette(state, options, callback, listed = true)` in the host module gains the flag, and `shortcut(state, keybinding, callback, opts)` calls it with `false` after it builds Logseq's key. The host module's `palette()` export passes the flag to `live.js`, and `live.js` leaves commands with `listed: false` out of the palette's items while its key listener still finds them. Keys stay unique across both kinds, and a shortcut and a palette command with the same `key` from one plugin collide, as they share Logseq's id.

Alternative considered: a second list for shortcuts with its own key listener. Rejected: it would repeat the key checks, the modes and the run, and two lists could give one key to two commands.

### A shortcut with no key left registers nothing

The palette call still registers a command whose key it refused, because the person can run the command from the palette. A shortcut has no other way to run, so when the host refuses every key it logs the warning it logs for the palette call, registers nothing, and returns a function that does nothing. An empty or missing binding, or a callback that is not a function, does the same without a key warning.

### The callback receives the palette command's argument

The callback gets `{ key, label, block, blocks }`, with `label` from `opts.label` or an empty string, as a palette command's does. Logseq passes the command's fields and the edited block's `uuid`; the live view names blocks with `host.block`, as it does for every plugin call.

## Risks / Trade-offs

- [A plugin expects Logseq to bind a key the live view uses, such as `mod+enter`] → The host logs a warning under the plugin's id, so the author sees why the key does nothing; the rule is the palette call's.

## Open Questions

None.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
