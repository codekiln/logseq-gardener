**Decision:** The live host gains `insertAtEditingCursor(text)`, `getEditingCursorPosition()` and `getEditingBlockContent()`, named as Logseq names them rather than `insertAtCursor`, `cursorPosition` and `editingText` as the issue sketched, so a ported plugin reads the same with `host.` in front, as `setBlockCollapsed` and `moveBlock` do. A plugin's `/` command, palette command or key run from the block editor now keeps the person editing, as Logseq does: the editor saves the block as before, opens again on the saved block with the same selection, and only then calls the callback. Nothing here waits on codekiln.

## Context

The live view's block editor is a `<textarea>` that `live.js` opens over a block. It sends its text to `lsg lsp` when the person leaves it, and closes. Each path that runs a plugin's callback from it today saves and closes the editor first:

- a `/` command from `host.registerSlashCommand` removes the typed `/` text, saves, closes, and calls the callback with the saved block's name;
- a palette command from `host.registerCommandPalette` saves, closes and calls the callback with `block`;
- the same command's key does what the palette does.

So today a callback never finds an editor open, and `host.edit` on the block reads and writes the saved text.

Logseq 0.10.15, read at the `0.10.15` tag:

- `insert_at_editing_cursor` calls `commands/simple-insert!` on the editing input and focuses the input; with no editing input it does nothing ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L505-L526)). `simple-insert!` puts the text at the selection's start and keeps any selected text after it, with the caret after the inserted text ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L409-L434)).
- `get_editing_cursor_position` answers `cursor/get-caret-pos` of the input: `pos`, the caret's offset in the text; `left` and `top`, where the caret's character is drawn inside the input; and `rect`, the input's bounding rectangle. With no editing input it answers nothing ([`cursor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/cursor.cljs#L24-L48)).
- `get_editing_block_content` answers the editor's text as it stands, before any save.
- A palette command's `invoke-command` closes the palette and runs the action without leaving the editor ([`command_palette.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/command_palette.cljs)), a key bound with `mode: 'editing'` runs while the editor has the focus, and a plugin's `/` command runs its callback with the editor open after it clears the typed `/` text.

This check reads Logseq's code at the tag; no headless check of the desktop app exists for plugin calls.

## Goals / Non-Goals

**Goals:**

- A plugin types at the caret from a `/` command, a palette command or a key, and the person keeps typing after it.
- The typed text behaves as the person's own typing: the text field's undo history holds it, `Mod+Z` takes it back as it takes back typing, and it reaches Neovim when the person leaves the block.
- A callback that edits the block with `host.edit`, as today's plugins do, keeps working.

**Non-Goals:**

- Logseq's `restoreEditingCursor`, `checkEditing` and `exitEditingMode`. They are small, but they belong with the editing state calls in their own issue.
- The `forward-pos` and `backward-pos` options of Logseq's internal `simple-insert!`. The plugin call takes only the text.
- Typing in a block of another page, or in the sidebar, where the live view opens no editor.

## Decisions

### Save, open again, then run

A callback that runs with the editor open finds the caret and the unsaved text. A callback that calls `host.text` or `host.edit` with the `block` it receives expects the block's saved text, as the specs promise today. Saving first and then opening the editor again keeps both: the name names the version that holds the person's text, and the reopened editor shows that same text with the caret where it was. The reopened editor shows the saved text, so it has nothing to send until the person or a plugin types in it. When the save changes nothing, the editor stays open and the callback runs at once.

A person can click another block while the save is on its way. Only the newest request to open an editor opens one, so the click wins and two editors never open at once; the callback then finds the editor the person chose, as a slow callback does below.

If the callback then calls `host.edit` on the block, Neovim's change redraws the block and the editor goes with it, as when a plugin edits a block someone is editing today. So a plugin that edits with `host.edit` sees what it sees now: the editor is closed once the edit lands.

Alternative considered: keep the editor open and never save before the callback. Rejected: the callback's `block` would name a version without the person's typing, and `host.edit` would then overwrite it or settle `stale`.

Alternative considered: keep today's close, and let `insertAtEditingCursor` open the editor again on the block. Rejected: a plugin can't know which block to type in, and `getEditingBlockContent` would answer nothing from every path.

### Type as a paste of plain text does

The editor already inserts pasted Markdown with `document.execCommand('insertText')`, which keeps the text field's undo history. The editor's `Mod+Z` saves the block and asks Neovim to undo, so it takes back the inserted text with anything typed after it, as it does for typing; the stand-in Neovim of the browser tests has no undo, so the tests check the text field's history. `insertAtEditingCursor` does the same at the selection's start, after collapsing the selection there, so selected text stays after the inserted text as in Logseq. The `input` event that follows grows the editor and updates the completion menu, as typing does. A browser without `insertText` gets `setRangeText` and an `input` event, as the paste does. The call focuses the editor, as Logseq's does.

An editor whose save is on its way is read-only, so the call types nothing there: the text would be lost when the save lands.

### Where the caret is drawn

`live.js` already measures where the caret is drawn to place the completion menu. `getEditingCursorPosition` uses the same copy of the text: `left` and `top` are the caret's place measured from the editor's top-left corner, at the top of the caret's line, as Logseq measures them from its copy of the input. `rect` is the editor's `getBoundingClientRect()` as a plain object, so `rect.left + left` and `rect.top + top` are the caret's place in the window.

### Results

- `insertAtEditingCursor` settles with `true` when an editor took the text and `false` when none was open or the text was not a string. Logseq's settles with nothing, so the extra result costs a ported plugin nothing.
- `getEditingCursorPosition` settles with `{ pos, left, top, rect }`, or `null` with no editor.
- `getEditingBlockContent` settles with the editor's text, or `null` with no editor, where Logseq answers `nil`.

All three return promises, as every call from a Logseq plugin does.

### Only in the live view

The calls come through the host's `extend`, as `setBlockCollapsed` does, so a published site's host has none of them and `published-plugin-host` doesn't change.

### Logseq parity rule

These calls change and read one block's text in the editor and decide no page that `lsg` knows, so the page cases of `.claude/rules/logseq-parity.md` don't apply.

## Risks / Trade-offs

- [The editor closes and opens again when a command saves changed text, so the block redraws once before the callback runs.] → The caret comes back where it was, and the save was already there before this change.
- [A callback that awaits a slow request before typing can find the person moved on.] → The call types into whichever editor is open then, as Logseq's does; the reference says so.

## Migration Plan

No migration. Existing plugins see three new members, and a command run from the editor leaves the editor open after a callback that doesn't edit the block.
