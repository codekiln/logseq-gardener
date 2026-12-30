## Why

In Logseq, typing `/Link` in a block asks for a URL and a label and writes `[label](url)`, and `/Image link` writes `![label](url)`. The `/` menu in Neovim with `lsg` has neither, so a person who learned links from Logseq's menu finds nothing there ([Issue #2082 · Write a link from the / menu, as Logseq's /Link does](https://github.com/codekiln/logseq-gardener/issues/2082)).

## What Changes

- The `/` menu offers `Link` and `Image link` after `Block embed` and before `Underline`, in Logseq 0.10.15's order.
- `Link` writes `[]()` and `Image link` writes `![]()`. A client that takes snippets puts the cursor at the URL first and moves it to the label with `Tab`, as Logseq asks for the URL first and then the label. A client that takes no snippets gets the cursor at the URL.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion after `/` offers the link commands, with the cursor at the URL and then at the label.

## Impact

- `crates/logseq-gardener-sdk/src/index/slash_commands.rs` and the completion candidate, which gains a second cursor stop.
- `crates/logseq-gardener-lsp/src/features/completion.rs`, which writes the two stops as a snippet.
- The External Links audit page, the editing How To and the Neovim Cheat Sheet.
