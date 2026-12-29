## Context

Logseq 0.10.15's paste, `paste-copied-text`, wraps a pasted URL with `wrap-macro-url` when nothing is selected and the clipboard holds no HTML ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L49-L57), [paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L164-L166)). Inside a code block, `paste-text-in-one-block-at-point` wraps it the same way ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L197-L208)). `wrap-macro-url` writes:

- `{{video url}}` when `get-matched-video` matches the URL, with one regular expression each for YouTube, Loom, Vimeo and Bilibili ([text.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/text.cljs#L12-L23));
- `{{twitter url}}` for a URL that starts with `https://twitter.com` or `https://x.com`.

The wrap runs only on text that Logseq's `url?` reads as a URL, which needs a scheme. Each video pattern allows only `http:` or `https:`, so `youtube.com/watch?v=…` without a scheme stays as written. A pasted URL over selected text makes a Markdown link instead, which [PR #1628 · put a URL over selected text to make a link](https://github.com/codekiln/logseq-gardener/pull/1628) builds.

The plugin already sets buffer-local Normal-mode `p` and `P` in a graph buffer, which put text after a space on a lone `-` and otherwise run the key's global mapping, such as yanky.nvim's.

## Goals / Non-Goals

**Goals:**

- A pasted video or tweet URL plays or shows in Logseq and on the published site, with nothing new to learn.
- Every other paste works as before.

**Non-Goals:**

- Fetching a page's title or HTML. Neovim sees only the text of the clipboard, so the HTML branch of Logseq's paste does not apply.
- Insert mode's `<C-r>`, which inserts a register and is not a paste in Logseq's sense.

## Decisions

### Extend the `p` and `P` the plugin already sets

The buffer-local Normal-mode `p` and `P` gain one more case: a characterwise register that holds a video or tweet URL puts the embed. The register keeps the bare URL, the put is one undo step, and `.` repeats it, as for the put on a lone `-`. A count puts the embed that many times, as Vim's count does. A linewise register, and every other text, still runs the key's global mapping or Vim's own key.

Alternative considered: a separate key for an embed, which a person would have to learn for something Logseq does on every paste.

### Extend the `vim.paste` wrapper from PR #1628

The terminal's paste of one line, with no selection, writes the embed in place of the URL and hands it to Neovim's own `vim.paste`, so it goes in at the cursor in Insert and Normal mode as any paste does. It follows the same `paste_link` option, which turns off both of Logseq's changes to the terminal's paste. A second wrapper around `vim.paste` would work, but two wrappers of one function for one paste rule is harder to read.

### Logseq's patterns, translated

`lua/lsg/paste_macro.lua` holds Logseq's video patterns in Vim's very magic syntax and its tweet test, with links to the source, so a reader can compare them line by line. The match is case-sensitive, as in Logseq.

### Code blocks too

Logseq wraps a video URL pasted inside a code block too, so the plugin does the same. A person who wants the bare URL there pastes it in Insert mode with `<C-r>+`.

## Risks / Trade-offs

- [A person who wanted the bare URL gets an embed] → That is what Logseq does. `<C-r>+` in Insert mode inserts the bare URL, and `paste_link = false` turns it off for the terminal's paste. `p` and `P` have no setting of their own, as for the put on a lone `-`.
- [The embed put skips a global `p` mapping, such as yanky.nvim's] → yanky's highlight and its cycling through earlier yanks don't follow this put. The register stays as it was, so a second `p` still puts the bare URL's embed. Changing the register for the put would write the system clipboard with LazyVim's `clipboard=unnamedplus`.
- [Logseq's patterns accept some URLs that are not videos, such as `https://youtube.com/about`] → The plugin matches what Logseq matches, so a page shows the same embed in Logseq and in Neovim.
- [The terminal's paste of a URL sent in several parts] → Only long text arrives in parts, and a URL that long gets no embed, as for the link in PR #1628.

## Open Questions

None.
