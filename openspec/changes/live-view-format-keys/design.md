**Decision:** The browser handles the formatting keys alone, with no change to `lsg lsp`. Each key rewrites the block editor's text and selection the way Logseq 0.10.15's `format-text!` and `html-link-format!` do, with the Markdown markers from Logseq's `config.cljs`. The new text reaches Neovim when the person leaves the block, like typed text.

## Context

The block editor in `live.js` is a textarea. It sends its text to Neovim on Escape, on blur and with the outline keys, and it keeps Neovim's undo for `Mod+Z`.

Logseq 0.10.15 binds `:editor/bold` to `mod+b`, `:editor/italics` to `mod+i`, `:editor/highlight` to `mod+shift+h` and `:editor/strike-through` to `mod+shift+s` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L220-L231)), and `:editor/insert-link` to `mod+l` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L340-L341)). The handlers are in [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L106-L196):

- `get-selection-and-format` trims spaces from both ends of the selection, so a selected `word ` wraps as `**word** `.
- `format-text!` checks whether the marker sits just before and just after the selection. If it does, the key removes both markers and selects the same text. Otherwise the key wraps the selection, and the caret lands after the selected text, inside the closing marker. With no selection the key writes both markers and puts the caret between them, so a second press removes them again.
- The Markdown markers come from [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L196-L241): `**` for bold, `*` for italics, `~~` for strikethrough and `==` for highlight. The issue names `^^` for highlight, which is the marker Logseq writes in Org mode; Logseq renders both in Markdown, and its key writes `==`.
- `html-link-format!` with no selection writes `[]()` and puts the caret inside the brackets. With a selection that `mldoc-link?` reads as a link, it writes `[](link)` with the caret inside the brackets. With other selected text, it writes `[text]()` with the caret inside the parentheses.

## Goals / Non-Goals

**Goals:**

- The formatting keys a Logseq user knows format text in the browser as they do in Logseq, including the caret and selection they leave.

**Non-Goals:**

- Org-mode pages. `lsg` reads Markdown gardens, so the browser writes Markdown markers only.
- A link from the clipboard. Logseq's `mod+l` takes no clipboard text; pasting a URL over a selection is [Issue #2270](https://github.com/codekiln/logseq-gardener/issues/2270)'s area.
- Formatting keys in Neovim. Neovim already turns a selection into a link, and bold and italics there belong to Vim's own operators.

## Decisions

### Only the browser changes

The keys change one block's text, which the browser already holds. A server action was considered and rejected: it would add a round trip per key, and the edit would reach Neovim as a separate undo step from the typing around it. Sending the text on leave keeps the formatting and the typing in one edit, as Logseq saves the block once.

### `Mod` is Command on macOS and Control elsewhere

The undo keys already decide `Mod` this way, so the formatting keys share that test. The key must come without `Alt`, and `Shift` must match the binding, so `Mod+Shift+B` does nothing and the browser keeps its own meaning.

### A selected link is a URL, a page reference or a block reference

`mldoc-link?` asks Logseq's parser whether the selection is one link: a URL with a scheme, a `[[page]]` or a `((block))`. The browser has no Markdown parser, so it tests the same three shapes with a pattern: a scheme followed by `://` (or `mailto:`) and no spaces, `[[...]]`, or `((...))`. Text that only looks like a domain, such as `example.com`, is a label in both.

### The completion menu doesn't take the keys

The menu reacts only to keys without modifiers, so a formatting key with the menu open formats the text. The menu then asks again about the changed text, as it does after typing, so Enter never picks an item for text that has changed.

### Whitespace at the selection's ends stays outside the markers

Logseq moves the selection past the spaces at its ends, then trims every kind of whitespace from the selected text. So a selection that ends in a newline loses the newline, and a selection of only spaces repeats its text. The browser moves the selection past all whitespace at its ends instead, so a newline stays outside the markers, and a selection of only whitespace counts as no selection. Copying the lost newline and the repeated text was considered and rejected: neither is something a person would want, and in the common case of a selected word with a space after it both write the same text.

### Logseq parity rule

The keys change text within one block and decide no page `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [A browser keeps a key for itself, such as `Ctrl+L` or `Command+L` for the address bar.] → The editor cancels the browser's action for these keys while it has focus, as Logseq's web app does. Outside the editor the browser keeps every key.
- [Setting the textarea's text drops the browser's own undo for it.] → `Mod+Z` in the editor already sends the text to Neovim and undoes there, so the browser's own undo history isn't used.

## Migration Plan

No migration.
