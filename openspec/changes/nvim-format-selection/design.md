**Decision:** In visual mode, `<localleader>f` is a which-key group named `format` whose keys are the letters of Logseq's keys: `\fb` bold, `\fi` italics, `\fh` highlight, `\fs` strikethrough. Each key runs `:Lsg bold`, `:Lsg italic`, `:Lsg highlight` or `:Lsg strike` on the selection, and the plugin's Lua rewrites the selection in one change, the way Logseq 0.10.15's `format-text!` does and the live view's block editor already does. Afterwards Neovim is in Normal mode on the last character of the text, and `gv` selects that text again.

## Context

Logseq 0.10.15 binds `:editor/bold` to `mod+b`, `:editor/italics` to `mod+i`, `:editor/highlight` to `mod+shift+h` and `:editor/strike-through` to `mod+shift+s` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L220-L231)). The handler is `format-text!` in [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L131-L163):

- `get-selection-and-format` moves the selection past the spaces at its ends, so a selected `word ` wraps as `**word** `.
- When the marker sits just before and just after the selection, the key removes both markers and selects the same text. Otherwise it wraps the selection, and the caret lands after the text, inside the closing marker.
- With no selection the key writes both markers and puts the caret between them.
- The Markdown markers come from [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L196-L241): `**`, `*`, `==` and `~~`.

[PR #2291 · format text with Logseq's Mod keys in the block editor](https://github.com/codekiln/logseq-gardener/pull/2291) gave the live view's block editor these keys, with the same rules, in `live.js`. Neovim should write the same text for the same selection.

Places the keys could go, compared:

- **Single keys `\b`, `\i`, `\h`, `\s` in visual mode.** Shortest, but visual `\b` already sets priority B on the selected blocks, and the set would lose its shared letter.
- **The markers as keys, such as `\*` and `\=`.** Bold and italics both use `*`, so the set has no clean mapping.
- **mini.surround's `gsa`.** LazyVim ships mini.surround as an extra that is off by default, so the keys would not be there for most readers, and it would take two markers to make bold.
- **Insert-mode `<C-b>` and the like.** Closest to Logseq's own keys, but `<C-b>` and `<C-i>` already mean scroll and Tab in Neovim, and blink.cmp takes several Control keys while its menu is open.
- **A visual-mode group `\f`.** One more key than a single key, and the letters after it are Logseq's own: Logseq's `Mod+B` is `\fb`. In Normal mode `\f` opens the flashcards, and Visual mode has its own keys, as `\l` already shows: the link menu in Normal mode and *link the selection* in Visual mode.

## Goals / Non-Goals

**Goals:**

- A Logseq user who selects text in Neovim can bold, italicize, highlight or strike it, or undo that, with one key whose letter matches Logseq's.
- Neovim and the live view write the same text for the same selection.

**Non-Goals:**

- Dot-repeat of a formatting key. Vim's `.` repeats the last change from Normal mode, and a visual key would need an operator to repeat on new text; worth doing if readers ask for it.
- A selection over more than one line, and linewise or block selections. Logseq wraps text within one block, and one line of a page file holds most blocks; a selection over lines could wrap the indentation of a block's next line.

## Decisions

### The plugin's Lua edits the text, not a server command

[Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md) puts an action that writes to the file, such as `collapsed::` or `id::`, in a server command so every editor gets it. Formatting the selection is different: it changes only the characters around the selection, decides nothing about the block's properties or the outline, and needs the selection, which only the editor holds. `\l` makes a link from a selection the same way, in `lua/lsg/link.lua`, and the live view formats its text in the browser. A server command was considered and rejected: it would add a round trip per key for an edit Lua makes in one `nvim_buf_set_text`, and the other editors `lsg` serves have their own bold keys. The rule's table gains a row for an edit of the selected text alone, so the next feature of this kind finds the answer there.

### Whitespace at the selection's ends stays outside the markers

The live view moves the selection past the whitespace JavaScript's `trim` removes, no-break spaces included, and a selection of only whitespace counts as no selection. Neovim trims the same characters, so both write the same text. With no text left to wrap, the markers go where the selection ended and Insert mode starts between them, as with no selection.

### Normal mode after the key, with `gv` on the text

Logseq leaves its caret inside the closing marker. Insert mode is the LazyVim form of Logseq's editing cursor, and `\l` starts Insert mode because a link needs its other half typed. Bold needs nothing more, so the keys leave Neovim in Normal mode with the cursor on the last character of the text, where Logseq's caret is, and set the `'<` and `'>` marks on the text so `gv` selects it again. A person makes text bold and italic with `\fi` then `gv\fb`, and `a` types on inside the markers. The other order takes a `*` off instead, because inside `**` the `*` on each side reads as the italics marker; Logseq and the live view do the same, so Neovim keeps it.

### The subcommands carry Logseq's names

`:Lsg bold`, `:Lsg italic`, `:Lsg highlight` and `:Lsg strike` follow Logseq's command names `:editor/bold`, `:editor/italics`, `:editor/highlight` and `:editor/strike-through`, cut to one word each. Separate subcommands were chosen over one `:Lsg format <style>`, because `format` already means aligning the tables on save, and completion lists them beside `:Lsg link`.

### Logseq parity rule

The markers are plain text and decide no page `lsg` knows, offers, shows or publishes, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [A reader expects `\f` in Visual mode to open the flashcards, as in Normal mode.] → which-key shows the `format` group as soon as `\` is pressed in Visual mode, and the flashcards have no meaning for a selection.
- [A person selects text with `V` and expects it formatted.] → The key changes nothing and says to select text on one line, as `\l` does.

## Migration Plan

No migration.
