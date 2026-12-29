## Why

In Logseq 0.10.15, a highlight you make in its PDF viewer becomes a block on a page named `hls__` and the PDF's name, and a click on that block, or on a reference to it, opens the PDF at the highlighted page ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1975-L1996), [`open-block-ref!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L220-L237)). In LazyVim, `gx` on such a block does nothing, so notes taken in Logseq lose their way back to the source. [Issue #1418](https://github.com/codekiln/logseq-gardener/issues/1418) asks for this, or for a reason to leave it to Logseq. Neovim can't show a PDF, so `lsg` can't make a highlight; it can follow one. The design's Context weighs where the page number goes.

## What Changes

- `gx` on a highlight block of an `hls__` page, or on a `((uuid))` reference or embed of one, opens the PDF at the highlight's page.
- The PDF opens in the reader the system uses for PDFs, told the page when it is a reader `lsg` knows, such as Papers, Evince, zathura, Okular or sioyek. A new `pdf_reader` option names another reader's command.
- A reader `lsg` can't tell a page opens the PDF at its first page, and a notice says which page the highlight is on.
- Making a highlight stays in Logseq; the audit records why.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: document links for a PDF highlight block and for each reference to one, targeting the PDF with `#page=<n>`.
- `neovim-plugin`: `gx` opens a PDF link with a page in a reader that is told the page, and the `pdf_reader` option.

## Impact

- The SDK index, a new module beside `video_links.rs`, and `features/links.rs` in the language server.
- A new `lua/lsg/pdf.lua`, the `open_link` key in `lua/lsg/keys.lua`, and the `pdf_reader` option in `lua/lsg/init.lua`.
- The Assets audit page, the How To on editing a graph in Neovim, the Neovim Cheat Sheet and the plugin's help.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
