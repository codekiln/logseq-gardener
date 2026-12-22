## Context

Logseq 0.10.15 binds `mod+l` to `html-link-format!` ([config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L340-L341), [editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L170-L192)). For a Markdown page it writes:

- with nothing selected, `[]()`, and puts the cursor between the brackets;
- with a selection that `mldoc-link?` reads as one link, a URL such as `https://example.com`, a page reference or a block reference, `[](selection)`, and puts the cursor between the brackets;
- with any other selection, `[selection]()`, and puts the cursor between the parentheses ([config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L253-L303)).

The plugin already has `<localleader>l` in normal mode for the menu of actions on the link under the cursor. Visual mode has no `<localleader>l`, in the plugin or in LazyVim.

## Goals / Non-Goals

**Goals:**

- A person selects text with `v`, presses one key, and types the other half of the link, as in Logseq.
- The key has a mnemonic, and clashes with nothing in LazyVim.

**Non-Goals:**

- Pasting a URL over selected text, which Logseq turns into a link ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L143-L146)). That changes Neovim's visual `p`, which LazyVim's yanky.nvim extra also maps; it gets its own issue.
- The `/Link` command of Logseq's slash menu. The plugin has no slash menu for it yet.
- A server command. The edit is plain text in one line, and every editor already has its own way to wrap a selection.

## Decisions

### `<localleader>l` in visual mode, for link

Logseq's key is `mod+l`, and `<localleader>l` already acts on links in normal mode, so the same letter acting on the selection in visual mode is easy to remember: in normal mode `\l` acts on the link under the cursor, in visual mode it makes one. Vim keys often do related things in the two modes, as `>` and `gq` do.

Alternatives considered: `<localleader>k`, after the `Ctrl-k` that many editors use for a link, which has no tie to Logseq; `gl`, which LazyVim does not map but which reads as "go to line".

### The key runs `:Lsg link` on the selection

The key types `:Lsg link`, so Neovim adds the `'<,'>` range and the command reads the selection from the `'<` and `'>` marks and `visualmode()`, as `\t` runs `:Lsg task` on a selection. With no range, `:Lsg link` writes `[]()` at the cursor, which matches Logseq's `mod+l` with nothing selected.

### Insert mode afterwards

Logseq leaves the cursor where the person types next. The plugin puts the cursor at the same spot and starts Insert mode, so the person types the URL or the label at once, as after `c`. The link is one change, so one `u` undoes it.

### Only a selection on one line

A Markdown link cannot hold a line break. A selection over several lines, a linewise selection or a block selection writes nothing and says to select text on one line.

## Risks / Trade-offs

- [The command reads the marks of the last selection] → With a range, the command uses the selection only when its marks lie inside the range's lines, and otherwise says to select text first.
- [`mldoc-link?` is Logseq's parser] → The plugin reads a selection as a link when it is a URL with a scheme and `://`, a `[[page]]` reference or a `((block))` reference, the forms the parser reads as one link in a Markdown page.

## Open Questions

None.
