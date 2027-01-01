**Decision:** `live.js` keeps one list of commands, each with Logseq's id, Logseq's English name, its keys, and the places it acts: the block editor, the selection or the page. `Mod+Shift+P` opens a palette that filters the list with the shared fuzzy score of `site/fuzzy.js`, and a chosen command runs by sending its own key to where the palette opened, so the palette and the key never do different things. The block editor keeps its text and caret while the palette has the focus.

## Context

The live view's keys are handled in `live.js` by the block editor's own `keydown` listener and by `document` listeners for the selection, select-all, folds and undo. Each decides from the event's key and modifiers, and calls functions that live inside the editor's closure, such as `send('cycle')`. The editor saves its text and closes on `blur`.

Logseq 0.10.15 binds `mod+shift+p` to `:command-palette/toggle`, which opens its search dialog filtered to commands ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L366-L367)). The commands come from `command-palette/global-shortcut-commands`: the shortcuts of the handler groups `:shortcut.handler/editor-global`, `:shortcut.handler/global-prevent-default` and `:shortcut.handler/global-non-editing-only` ([`command_palette.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/command_palette.cljs), [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L649-L745)). Each is shown with its name from the `:commands` map of `en.edn` and its binding. `top-commands` sorts by id, then by how often the person ran each command, and reverses, so with no history the list is in reverse id order. A query keeps the commands with a fuzzy score above zero, at most twenty, best first ([`search.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L79-L90)).

## Goals / Non-Goals

**Goals:**

- A person finds a live view command by part of its Logseq name, sees its key, and runs it.
- One list of commands that [Issue #2335](https://github.com/codekiln/logseq-gardener/issues/2335) can add plugin commands to.

**Non-Goals:**

- Ordering by how often the person ran a command. Logseq keeps that history in local storage; the view lists in Logseq's order for a person with no history. It can follow with #2335, which adds commands of its own.
- Pages, blocks and the other groups of Logseq's search dialog. The palette opens in commands mode only.
- The palette on the published site. Its commands edit the buffer, which the site doesn't have.

## Decisions

### Run a command by sending its key

Each built-in command runs by sending a `keydown` for its key to the block editor, when the palette opened there, or to the page. The listeners that handle a real key handle it the same way. Calling the key's function directly was considered and rejected: the editor's functions live inside the closure of each open editor, so each command would need a second way in, and the palette could drift from the key. A plugin command in #2335 will bring its own function, which the list entry holds in place of keys.

### List Logseq's palette commands, not its editing-only keys

Logseq's palette leaves out the keys of `:shortcut.handler/block-editing-only`, such as bold, italics, highlight and strikethrough, so the view's palette leaves them out too. The issue asks for the formatting keys; `HTML Link` is the one Logseq lists. The view lists `Select content above` and `Select content below`, Logseq's names for `Shift+Up` and `Shift+Down`, which extend the selection; Logseq's `Select block above` is `Alt+Up`, a key the view doesn't have. `Search commands` itself is left out. `Select all blocks` is listed with the key [Issue #2330](https://github.com/codekiln/logseq-gardener/issues/2330) added.

### List only the commands that act here

Logseq lists every command wherever the palette opens, and a command that has nothing to act on does nothing. The view lists only the commands that act where the palette opened, such as `Edit selected block` only with a selection, so each item the person runs does something. This differs from Logseq only by leaving out items that would do nothing.

### Keep the editor open behind the palette

The editor saves its text and closes when it loses the focus. While the palette is open, the editor's `blur` does nothing, and when the palette closes, the focus goes back to the editor with its caret and selection, before the command's key is sent. A click outside the palette closes it without giving the editor the focus back, so the editor saves its text and closes, and the click then acts as it would have.

### Share the fuzzy score

The live view's script gets `site/fuzzy.js` at the `// __LSG_FUZZY__` marker, as the site's search and All pages scripts get it, so the palette scores names the way the site scores page names. Both the query and the name are lowercased first, as Logseq's `search-normalize` does before it scores.

### Show keys as the How To writes them

The palette shows `Cmd` on macOS and `Ctrl` elsewhere, joins modifiers with `+`, and separates two keys for one command with ` | `, as Logseq's `binding-for-display` does.

## Risks / Trade-offs

- [A sent key is not a real key press, so the browser does nothing by default for it.] → Every listed command is one the view's listeners handle themselves and mark with `preventDefault`. A key the browser would handle on its own, such as typing or moving the caret inside the text, is not listed.
- [Copy needs the clipboard, which a browser allows only after a real key press or click.] → The command runs within the Enter or click that chose it, so the browser still counts it as the person's action.

## Migration Plan

No migration.
