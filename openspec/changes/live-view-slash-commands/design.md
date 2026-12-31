**Decision:** `/_lsg/live/complete` answers `/` and `<` commands too, from the same ranked candidates that `textDocument/completion` turns into items. For each command, `lsg lsp` applies the command's text and its edits to the page text with the editor's text in place of the block. When the result changes only the block's own lines, the item carries the block's new text and its cursor stops, and the browser writes them into the editor. Otherwise the item is marked to go to the buffer, and picking it posts `/_lsg/live/edit` with a new `command` action that names the item; `lsg lsp` runs the same completion again and sends the result to Neovim as one edit, confirmed as the outline keys' edits are.

## Context

`/_lsg/live/complete` ([Issue #2239](https://github.com/codekiln/logseq-gardener/issues/2239)) writes the editor's text in place of the block's own lines, runs `completion::items_at` at the caret, and returns items for links, tags and properties only. `items_at` asks the SDK's `completions_for` for ranked candidates and turns each into an LSP item: a snippet when the client takes snippets, and `additionalTextEdits` from the candidate's `block_edits`.

A `/` or `<` candidate carries what the browser needs: `insert`, the text in place of the typed command; `cursor` and `second_stop`, where the caret goes in that text; and `block_edits`, edits elsewhere in the page, such as the task marker `/TODO` puts at the start of the first line or the planning line `/Scheduled` adds after it. A template's `insert` holds new blocks, and `/Number children` edits each child block.

The block editor's `send(action)` posts `/_lsg/live/edit`; `lsg lsp` makes the new page text, sends it to Neovim as one edit, and answers once Neovim's change arrives, with the line and caret where the editor opens again.

Logseq 0.10.15 opens the command menu on `/` and the block command menu on `<` ([`commands` and `block-commands` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L34-L103)), and each command runs steps that write text, move the caret, change the block's first line or insert a template's blocks ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs)).

## Goals / Non-Goals

**Goals:**

- The browser offers the commands Neovim offers, in the same order, and each writes what it writes in Neovim, with the caret in the same place.
- A command that changes only the block stays in the editor until the person leaves the block, as typing does.
- A command that changes other blocks reaches the buffer whole, never half written into the editor.

**Non-Goals:**

- `((` block references ([Issue #2241](https://github.com/codekiln/logseq-gardener/issues/2241)), which reuses this menu.
- Logseq's pickers that `lsg lsp` leaves out of its commands, such as `Date picker`, and the template search Logseq opens: each template is a command of its own, as in Neovim.

## Decisions

### Apply the command on the server, not in the browser

`lsg lsp` applies the candidate's `insert` and `block_edits` to the edited page text, so the browser never reasons about ranges outside the editor. Alternative considered: send the LSP item and its `additionalTextEdits` to the browser and apply them in `live.js`. Rejected: the edits are in page coordinates, a second copy of edit logic would drift from Neovim, and the browser could not tell which edits leave the block.

`completion.rs` splits `items_at` into `found_at`, which returns the context and the ranked candidates, and `items_of`, which turns them into items as before. The live view ranks once with `found_at` and branches on the context. The live view reads candidates from `found_at` for `/` and `<` contexts. First-party plugin items carry no command steps, so they stay out of the command menu.

### A command stays in the editor when only the block's lines change

After applying a command, `lsg lsp` reads the block's own lines on the same line of the new text and writes them back with `blocks::write_block`. When that gives the same page text, the command changed only the block: the item carries `content`, the block's new text, and `stops`, the caret stops in it, in UTF-16 code units. Writing the block back is also the check that the lines have the indent the editor's text maps to, so a command whose lines are indented some other way goes to the buffer instead of losing its indent.

The stops follow the snippet `items_at` gives Neovim: the cursor, then the second stop and the end of the inserted text when the command has a second stop, such as `/Link`. The browser puts the caret at the first stop. While stops remain, `Tab` moves to the next one instead of indenting the block, and the browser shifts the later stops by what the person types before them, as Neovim's snippet session does. A page link or tag picked at a stop, such as a `[[` link typed in a link's label, moves the later stops too, so the session outlives the menu, as Neovim's does. The session ends at the last stop, when the person moves the caret away with an arrow key, `Home`, `End` or a click, or when the editor closes.

### A command that changes other blocks goes to the buffer when picked

Such an item carries `buffer: true` and no text. Picking it posts `/_lsg/live/edit` with `action` `command`, the editor's text as `content`, the caret as `caret` and the item's `label`. `lsg lsp` runs the completion again at that caret, takes the command with that label, applies it, and sends the change through the same path as the outline keys. The answer names the block that holds the command's caret and the caret in it, so the editor opens there, as Logseq leaves the caret in the template's last block. When the command is no longer offered, such as after another editor changed the page, the answer is `stale`, as for any outline key.

Alternative considered: carry the new page text in the menu item and post it back. Rejected: the browser would hold and resend the whole page, and a page that changed meanwhile would be overwritten.

### The browser asks on `/` and `<`

The browser asks when the text before the caret on its line holds `/`, or starts with `<`, besides the triggers for links and properties. `lsg lsp` decides whether a context starts there, so a `/` inside a URL gets no items and the menu stays closed.

### Logseq parity rule

The commands decide no page that `lsg` knows, apart from `/Template`, whose templates the `language-server` capability already lists, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [A command such as `/DOING` reads the clock, so the item shown and the command run on pick could differ by a minute.] → The item that goes to the buffer is computed again on pick, so it writes the time of the pick, as Neovim does when the item is accepted.
- [Another live view change touches the same `keydown` handler, such as `Up` and `Down` between blocks.] → The menu and the snippet session take their keys first, as the completion menu already does, so the order of merges does not matter.

## Migration Plan

No migration.
