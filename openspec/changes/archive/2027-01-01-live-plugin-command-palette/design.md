**Decision:** A live plugin adds a command with `host.registerCommandPalette({ key, label, keybinding }, callback)`. The live host module keeps the plugins' commands, and `live.js` merges them into the palette's one commands list each time the palette opens, with the id `plugin.<plugin id>/<key>` Logseq gives them, so they sort and filter as the view's own commands do. Run from the block editor, a command saves and closes the editor as a plugin's `/` command does, then calls the callback with `{ key, label, block, blocks }`: `block` names the edited block, and `blocks` names the selected blocks. A `keybinding` binds the command to its key only when the key is a combination with Mod or Ctrl that types nothing, edits nothing, and that neither the view, the browser nor an earlier plugin command uses; otherwise the host logs a warning and registers the command without the key.

## Context

The command palette ([Issue #2334](https://github.com/codekiln/logseq-gardener/issues/2334), PR [#2352](https://github.com/codekiln/logseq-gardener/pull/2352)) keeps one list of commands in `live.js`. Each entry has Logseq's id, its English name, its keys and `where`: the places it acts, out of the block editor, the selection and the page with neither. The palette shows the entries that act where it opened, filtered with the site's fuzzy score, and runs one by sending its first key to where it opened.

The live host module, `crates/logseq-gardener-lsp/src/features/live/host.mjs`, already keeps the plugins' `/` commands ([Issue #2243](https://github.com/codekiln/logseq-gardener/issues/2243)): the SDK's `host.mjs` adds `registerSlashCommand` to the host object through it, with the plugin's state, so a callback runs through `call`, a thrown error is logged under the plugin's id, and a plugin whose `setup` throws loses its commands. Picking a plugin's `/` command saves the block's text with the editor's `send`, closes the editor and, once the page shows the saved text, calls the callback with `{ block }`.

Logseq 0.10.15 turns `registerCommandPalette` into a palette command with the id `plugin.<plugin id>/<key>`, the label as its name, and the key from `keybinding.binding`, or `keybinding.mac` on macOS ([`plugin.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L289-L315)). `keybinding.mode`, one of `global`, `non-editing` and `editing`, picks the shortcut handler, so a key works everywhere, only outside the editor, or only in it. Running the command calls the callback with the command's fields and the `uuid` of the block being edited, or none ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L499-L500), [`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L729-L733)). Logseq registers a plugin's key even when the key is taken.

## Goals / Non-Goals

**Goals:**

- A plugin author who wrote `registerCommandPalette` for Logseq writes the same call for `lsg`, and the command shows up in the palette under its label.
- A plugin's command acts on what the person is working on: the edited block or the selected blocks.
- A plugin's key never takes a key from the live view or from another plugin.

**Non-Goals:**

- `registerCommandShortcut`, which binds a key without a palette entry. It reuses this change's key handling, so it can follow in its own pull request.
- Key sequences such as `g n` for a plugin command. The site already reads `t` and `g` as the start of its own sequences.

## Decisions

### The palette's one list takes the plugins' commands

Each time the palette opens, `live.js` asks the host module for the plugins' commands and adds them to its own list, each as `{ id: 'plugin.<plugin id>/<key>', name: label, keys, where, plugin }`. The list then sorts in the reverse order of the ids, as Logseq lists commands no one has run, so plugin commands, whose ids start with `plugin.`, come before the view's `editor/` commands, as in Logseq. The fuzzy filter and the key shown beside the name need no change.

`where` comes from `keybinding.mode`: `editing` acts in the block editor, `non-editing` on the selection and on the page, and `global`, or no mode, everywhere. This keeps the palette's rule that it lists only the commands that act where it opened, and matches where Logseq's key works.

Alternative considered: a separate palette section for plugins. Rejected: Logseq shows them in one list, and two lists would need two filters.

### Run as a `/` command runs

From the block editor, the command runs as a plugin's `/` command does, without removing any text: the editor saves its text as leaving the block does, closes, and once the page shows the saved text, the host calls the callback with `block` set to that block's name and `blocks` empty. The editor closes for the reason the `/` command's does: a callback that calls `host.edit` writes to Neovim's buffer, and an editor left open with older text would overwrite that edit on its next save. From a selection, the callback receives `block: null` and `blocks` with the selected blocks' names, in page order, and the selection stays. On the page with neither, it receives `block: null` and empty `blocks`. The callback also receives the command's `key` and `label`, as Logseq passes the command's fields.

`live.js` reaches the editor's save through a map from each open editor to a function that saves it and then calls a given function with the saved block's element. The palette's own commands keep running by their keys.

Alternative considered: keep the editor open and call the callback with its unsaved text. Rejected: two writers of one block, the editor and the plugin, would need a merge the live view doesn't have.

Alternative considered: pass only `block`, as Logseq passes only the edited block's `uuid`. Rejected: the issue asks for the selected blocks, and without them a command run on a selection would not know what to act on.

### Which keys a plugin can take

The host reads `keybinding.binding`, a string or a list of strings, or `keybinding.mac` on macOS, and writes each key in one form: modifiers in the order `mod`, `ctrl`, `meta`, `alt`, `shift`, then the key in lower case, where `mod` is Command on macOS and Control elsewhere, as Logseq's `mod` is. A key stays unbound, with a warning logged under the plugin's id, when it:

- is a sequence, such as `g n`;
- has neither Mod nor Ctrl, because the editor reads those keys as typing, Option on macOS and AltGr elsewhere included, and the site reads `t` and `g` as the start of its sequences;
- has an arrow, Home, End, Page Up, Page Down, Backspace or Delete as its key, because the text field moves the caret or deletes text with those keys and any modifier;
- is a key the live view already uses: its palette commands' keys, its formatting and paste keys, `Mod+Shift+P`, the site's search key, and on macOS the text field's own Control keys such as `Ctrl+E`;
- is a browser key a person expects to keep, such as `Mod+S`, `Mod+W` or `Mod+F`;
- is a key an earlier palette command took, from the same plugin or another.

`live.js` keeps the view's and the browser's keys on `window.logseqGardenerLive`, where the host module reads them. A second command with the same `key` from one plugin would give two entries one id, so it is not registered.

The command itself is still registered, so the person finds it in the palette.

A bound key runs the command where its `where` allows, from a listener on the document in the capture phase, so it reaches the command before the editor's own key handling. The key does nothing while the focus is in a text field other than the block editor, such as the palette's input or a plugin's own field, or in the block menu. A held key runs the command once, a key event a script sends runs nothing, and a key with AltGr, which types, runs nothing.

Alternative considered: let the plugin's key win, as Logseq does. Rejected: the issue asks that a plugin never replace a key the live view has, and a reader who learned the view's keys would lose one to a plugin without warning.

### Logseq parity rule

The commands decide no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [A plugin removes its command while the palette lists it.] → The palette reads the commands each time it opens, and running a removed command does nothing.
- [Sibling changes in the same `live.js`, such as [Issue #2331](https://github.com/codekiln/logseq-gardener/issues/2331) and [Issue #2341](https://github.com/codekiln/logseq-gardener/issues/2341).] → The change stays in the palette's code, a key listener and the editor's setup, so merges with sibling changes stay small.

- [A command that changes several selected blocks gets `stale` after its first edit, because a name without a `uuid` holds for one page version.] → The reference says so; [Issue #2364](https://github.com/codekiln/logseq-gardener/issues/2364) tracks changing several blocks in one command.

## Migration Plan

No migration. The host API stays at version `1`; a plugin that doesn't call the new member works as before.
