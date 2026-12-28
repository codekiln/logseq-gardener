## Context

Logseq 0.10.15's paste, `editor-on-paste!`, calls `paste-copied-text` ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L118-L146)). It reads the selection with `get-selection-and-format`, which leaves spaces at either end out of it ([editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L106-L129)). With text selected:

- when the pasted text and the selection are both URLs, or either is a URL and the selection lies inside a `[..](..)` link, the paste replaces the selection;
- otherwise, when either is a URL, `html-link-format!` writes `[selection](pasted)` for a pasted URL, or `[pasted](selection)` for a selected URL ([editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L170-L199)).

Logseq's `url?` accepts a string that the browser's `URL` parses with an origin ([util.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util.cljs#L82-L91)). Logseq Desktop runs in Electron, whose Chromium gives an origin to `http:`, `https:`, `ftp:`, `ws:`, `wss:` and `file:` URLs, and none to `mailto:` or other schemes, which Logseq pastes as plain text. This change has not been checked in the app.

A LazyVim user pastes in two ways. The terminal's paste, `Cmd-V` on macOS, reaches Neovim as a bracketed paste and runs `vim.paste`. And LazyVim sets `clipboard=unnamedplus`, so `p` pastes the system clipboard. LazyVim's `coding.yanky` extra maps `p` and `P` in visual mode too.

[Issue #1352 · Turn selected text into a Markdown link, as Logseq's mod+l and paste do](https://github.com/codekiln/logseq-gardener/issues/1352) added `\l` and left the paste for this change.

## Goals / Non-Goals

**Goals:**

- Selecting text and pasting a URL makes a link, by either way of pasting, with nothing new to learn.
- Every other paste, and the person's own `p` mapping, works as before.

**Non-Goals:**

- Pasting a video or tweet URL as `{{video}}` or `{{twitter}}`: [Issue #1353 · Paste a video or tweet URL as an embed, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1353).
- A server command. The edit is plain text in one line, as for `\l`.

## Decisions

### Wrap `vim.paste`, as markdown.nvim does

[tadmccorkle/markdown.nvim](https://github.com/tadmccorkle/markdown.nvim) (MIT) turns a URL pasted over a visual selection into a link by wrapping `vim.paste`, and calls the wrapped function for every other paste. The plugin does the same, credited in the code, so the terminal's paste behaves as Logseq's `mod+v`. The wrapper acts only in a buffer the client is attached to.

### Also handle `p` and `P` in visual mode, and hand the rest on

With `clipboard=unnamedplus`, `p` is the paste LazyVim users type most. The plugin sets buffer-local `p` and `P` in visual mode. Each makes a link only when the rule applies, the register is characterwise and there is no count. Otherwise it runs the global visual-mode mapping for the key, found when the key is pressed, so yanky.nvim, which lazy.nvim may load late, keeps working; with no mapping it runs Vim's own key with the same register and count.

Alternatives considered: a separate key, which a person would have to learn for something Logseq does with paste; and changing only `vim.paste`, which leaves the `p` most LazyVim users type.

### Same rule for both

One function decides from the selected text, the pasted text and the line. It follows Logseq's order of tests, so a URL pasted over a URL, or over text inside a link, replaces as before.

### Cursor and registers

The link is one change, so one `u` undoes it. The cursor lands on the closing `)` in Normal mode, as after `p`. The registers are left as they were, since the selected text stays on the line inside the link.

### Keys still waiting run after the put

The fallback puts its keys at the front of the typeahead, so in a macro the keys after `p` run after the put. A lazy.nvim key stub loads its plugin and types the bare key again; the plugin keeps the first press's register and count for that second press.

## Risks / Trade-offs

- [A person who wanted to replace a selected URL with a word now gets a link] → That is what Logseq does. `c` replaces the selection, and the keys can be set to `false`.
- [A global `p` mapping whose right side types `p` again with remapping] → The plugin hands it on with the mapping's own remap setting; a right side that types plain `p` reaches Vim's key, as a mapping's right side that starts with its own key does.

- [`.` does not repeat a link] → The link is written with `nvim_buf_set_text`, which `.` does not record. Logseq has no `.`; a later change can write the link through an operator if people ask for it.
- [Logseq differs in small cases] → Pasting a URL over a selected `[[page]]` writes `[url]([[page]])` in Logseq and `[[[page]]](url)` here, which keeps the page reference readable. A paste that the terminal streams in several parts, which happens only for long text, never makes a link.
- [Expression mappings] → A global `p` mapping with `expr` is evaluated and its result typed, as Neovim would.

## Open Questions

None.
