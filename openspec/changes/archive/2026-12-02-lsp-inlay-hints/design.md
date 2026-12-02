## Context

`lsg lsp` already answers hover on a block reference with the block's page, parent blocks and first five lines, from `GardenIndex::block_summary`. The index records every block reference and block embed of a document as an `Occurrence` with its source range, and `GardenIndex::block` finds the block Logseq gives an id.

These facts shape the design:

- Neovim 0.10 and later draws an inlay hint as virtual text at the hint's position once `vim.lsp.inlay_hint.enable()` runs for the buffer. It asks for hints again after each change to that buffer. LazyVim turns inlay hints on for every server that advertises `inlayHintProvider`.
- The encode garden holds 172 files with a block reference. The page with the most holds 60.
- Logseq shows a block reference as the block's whole title line: [`block.cljs` in Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs).

## Goals / Non-Goals

**Goals:**

- Read what a block reference says on the line that writes it, in Neovim.
- Keep the hint short enough that the line stays readable.

**Non-Goals:**

- Ask the editor to fetch hints again, with `workspace/inlayHint/refresh`, when the referenced block changes in another file. Neovim fetches them again at the next edit of the page that shows them.
- Open the referenced block from a click on the hint. Go to definition on the reference already opens it.

## Decisions

### The hint is the block's first line that holds text

A hint shows one line: the first line of the block that is not blank, after the properties Logseq hides are removed. A heading shows without its `#` marks, as document symbols show it. Task markers, links and tags stay as written, so the hint matches what hover shows. A block without text gets no hint.

### A hint stops after 60 characters

Virtual text widens the line it sits on. The SDK cuts the line after 60 characters and adds `…`. Hover shows the rest.

### The hint sits after the reference, with a space before it

The hint's position is the end of `((uuid))` or of `{{embed ((uuid))}}`, and `paddingLeft` is true, so Neovim draws ` text` after the closing brackets. The file's text keeps its place on screen, and a reference in the middle of a sentence reads as the id followed by its text.

### A reference without a block gets no hint

The diagnostic for a block reference whose id no block writes already marks the reference. A second message on the same line would repeat it.

### The SDK reads each referenced block once per request

`GardenIndex::block_hints` keeps the text of each id it has read during one call, so a page that names one block many times reads that block once. It reuses the lines `block_summary` computes, through a shared function in `index/hover.rs`.

## Risks / Trade-offs

- [A hint goes stale when the referenced block changes in another buffer] → The next edit of the page that shows the hint fetches it again, and hover always reads the current text.
- [A client asks for the hints of a whole long page] → The request took 1.2 ms on the encode garden's page with 60 references.

## Resolved Questions

### 1 - Should a block embed get a hint too?

Yes. Neovim shows `{{embed ((uuid))}}` as written, which says as little as a reference does.

### 2 - Does codekiln's Neovim need a change in the dotfiles?

No. In headless Neovim with codekiln's LazyVim configuration and this build, `vim.lsp.inlay_hint.is_enabled()` was true on a garden page and the page listed its hints.

## Open Questions

None.
