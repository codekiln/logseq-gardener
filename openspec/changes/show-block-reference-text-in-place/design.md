## Context

`lsg lsp` sends an inlay hint with the referenced block's first line right after each `((uuid))`. The plugin's `lua/lsg/hints.lua` already rewrites the hints before Neovim draws them, to fix where a line wraps ([Issue #1841](https://github.com/codekiln/logseq-gardener/issues/1841)). The plugin hides a page link's brackets with `conceal` extmarks in `lua/lsg/brackets.lua`, which Neovim reveals on the cursor's line.

## Goals / Non-Goals

**Goals:**

- A line with a block reference reads like Logseq: the block's text, without the id.
- The id is there to edit on the cursor's line.
- A line wraps at its words, and the hidden id gives the row its columns back.

**Non-Goals:**

- Changing the server or what other editors show. The protocol has no way to hide text, so other editors keep the id and the hint after it.
- Showing more than the block's first line. The audit page records why.
- A separate switch. Logseq has none, and `<Space>uh`, which turns the hints off, also brings the ids back.

## Decisions

### Hide the reference with `conceal`, and keep the server's hint

The plugin adds a `conceal` extmark over the reference and over one space or tab before it, and leaves the hint where the server puts it, right after `))`, with its left padding. The line `see ((uuid)) more` then shows `see Store apart more` off the cursor's line and `see ((uuid)) Store apart more` on it. With no space before the reference, such as `x,((uuid))`, only the reference hides and the hint loses its left padding, so the text follows `x,` as it does in Logseq.

The plugin draws the marks in its own namespace each time Neovim's inlay hint handler runs, from the same hints, so a reference hides only while its text shows. A broken reference has no hint and keeps its id, as Logseq shows the id of a block it can't find. A decoration provider clears the marks when inlay hints are off for the buffer, because Neovim sends no request then and the handler never runs.

Alternatives, each tried in a headless Neovim at 60 columns with `linebreak` on:

- Hide the reference and the space after it, with the hint after that space, where `hints.lua` draws it for #1841. Neovim broke the line before the hint even when the hint fit in the row.
- Draw the text before the reference, at `((`. The same early break happened, and a hint could split inside a word.
- Draw the text over the reference with an `overlay`. A block's text is rarely as long as its id, so the row would keep a gap or cut the text.

The chosen layout keeps the hint unbroken next to the word before the reference. When the word and the text don't fit in what is left of the row, both move to the next row together, as two words joined by no space would.

### Hide nothing when the hint isn't a block reference's

The plugin hides only text that matches `((` a uuid `))` and ends where a hint starts, outside `{{embed …}}`. A task's clock summary sits at the end of its line, after no reference, and stays as it is.

## Risks / Trade-offs

- [`conceallevel` is 0 in the window] → Nothing hides, and the line looks as it did before. LazyVim sets 2.
- [`conceallevel` is 1 in the window] → Each hidden reference shows as one space, so the line reads `Kept  Store`. LazyVim sets 2.
- [The server stops] → Neovim drops the hints, and the plugin clears its marks on `LspDetach`, so the ids show again.
- [The marks and the hints come from the same answer but are drawn apart] → Both are drawn in the same handler call, and an edit moves the marks with the text until the next answer.
