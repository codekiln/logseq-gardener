## Context

The plugin's `fold` option folds a Logseq graph buffer with `vim.lsp.foldexpr()`, using the server's one range per block that spans more than one line. After the server's first folding answer, `lua/lsg/display.lua` closes the ranges of kind `region`, which the server gives to blocks that write `collapsed:: true` and to drawers. Nothing writes the property back. `lua/lsg/outline.lua` already edits it in one case: indenting a block under a collapsed sibling removes that sibling's `collapsed:: true`, as Logseq expands it.

[Issue #1166 · Write collapsed:: true when a fold key changes a block's fold in Neovim](https://github.com/codekiln/logseq-gardener/issues/1166) is the spec for this change. It asked for one check before building.

### Check first: the fold survives the server's new folding answer

Inserting `collapsed:: true` inside a closed fold changes the text, so `lsg lsp` sends new folding ranges. If Neovim reopened the fold on that answer, writing the line would undo the key that asked for it.

`experiments/fold-survives-refresh/` closes the fold at `- Apple cake` in the fixture page, inserts the line after `serves:: 8`, waits for the server's answer and reads the fold again. With Neovim 0.12.6 and `lsg` built from `560e365`:

```text
before: line 3 closed 3..8
right after the edit: line 3 closed 3..9
folding answers after the edit: 1 (waited: true)
after the answer: line 3 closed 3..9
```

The fold grows by the new line and stays closed after the answer. Neovim's `on_bytes` hook in `vim/lsp/_folding_range.lua` gives an inserted line the level of the line above it until the answer arrives, so the fold never opens in between. An open fold stays open when the line is removed.

### A second finding: new folds inside a closed fold start closed

While building the check, a test ran `u` after `zc` and then pressed `zR`, `zc` and `zo` before the server answered the undo. Until the answer arrived, the folds still matched the text from before the undo, and the nested block `- Peel four` had lost its own fold level. The answer arrived while `- Apple cake` was closed, and Neovim created the nested fold closed, as it does for any fold that appears inside a closed one. `zo` then opened only `- Apple cake`, so the plugin saw `- Peel four` closed and wrote `collapsed:: true` on it.

Neovim sends `textDocument/didChange` about 150 ms after an edit, and only then asks for folding ranges. A person rarely presses a fold key that fast after an edit, but a macro or a mapping can.

## Goals / Non-Goals

**Goals:**

- A fold key that closes or opens a block with children leaves the page saying what Logseq would write.
- The written line sits where Logseq 0.10.15 writes it, so Logseq and `lsg` read it and a diff shows one line.
- The edit undoes in one step and saves with the next write.

**Non-Goals:**

- Write folds that a mouse click in the fold column changes. Neovim reports no fold change event.
- Write folds for drawers or page properties, which Logseq never stores as `collapsed::`.
- Save the page. The edit waits for the next write like any other.

## Decisions

### Wrap the fold keys in the buffer

Neovim has no fold change event, so the plugin maps the eight keys the issue lists, buffer-locally, in normal mode. Each mapping runs `normal!` with the key and its count, so Neovim's own fold behaviour is unchanged, and then reconciles. An error from the key, such as `E490: No fold found`, is shown as Neovim shows it, and nothing is written.

Alternatives: a `CursorMoved` or timer check would catch mouse clicks too, but it would run on every move and write edits the person did not ask for at that moment. The issue chose key wrapping and accepted the gap.

### Reconcile every visible block, not only the one under the cursor

After a key, the plugin walks the blocks with children from the bottom up. For each block whose own fold is visible, meaning `foldclosed()` at its first line is that line or `-1`, it adds, fixes or removes the `collapsed::` line. A block inside a closed parent shows no fold of its own, so it keeps its line; this is why `zM` leaves a nested block's line alone. A block with `foldlevel()` of 0 has no fold yet, which happens before the server's first answer, so it also keeps its line.

This covers each block the key touched, and any fold the person changed some other way since. Tracking exactly which folds a key changed would need a snapshot of every fold before the key and would give the same result for the keys listed. Walking from the bottom keeps the line numbers above each edit right.

### Wait for folds that match the text before a key

Because of the second finding in Context, each mapping first waits until the server has answered for the buffer's current version, up to one second. The plugin records, from Neovim's `LspRequest` events, the buffer version each folding request was sent for and the version of the last request answered. When nothing has changed since the last answer, the key runs at once; measured in the fixture, a key right after an edit waits about 157 ms, the length of Neovim's change debounce. After a second without an answer, the key runs anyway.

Alternative: request folding ranges synchronously. Neovim's folds come from its own folding state, which only its handler updates, so a separate request would not change the folds the key acts on.

### Where the line goes

The line goes after the block's first line and the property lines right after it, at the block's indentation plus two spaces: `  collapsed:: true` under a top-level block, and a tab and two spaces under a block indented by one tab. A `collapsed::` line with another value is replaced by `collapsed:: true` when the fold closes, and removed when it opens, as Logseq 0.10.15 removes the property when a block expands. A block counts as having children when the next block starts deeper; a `- ` line inside a code fence starts no block, as in `outline.lua`.

## Risks / Trade-offs

- [A fold changed by mouse is not written] → The guide says so. The next fold key reconciles every visible block, so the file catches up then.
- [A key right after an edit waits for the server] → About 150 ms in practice, one second at most; with no edit pending the key runs at once.
- [A read-only buffer can't take the edit] → The plugin skips the reconcile when the buffer is not `modifiable`, and the fold still changes.
- [A page now changes on a fold key] → This is the requested behaviour. With `fold = false` the keys keep Neovim's own meaning and nothing is written.
