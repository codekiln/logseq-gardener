## Why

In Logseq, `Mod+.` zooms into the edited block and `Mod+,` zooms out to its parent, with `Alt+Right` and `Alt+Left` off macOS ([Issue #2387](https://github.com/codekiln/logseq-gardener/issues/2387), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). The live view has no zoom keys. A click on a bullet zooms through the site's outline script, but that zoom moves the block out of the page's outline, so the next redraw from Neovim leaves the zoomed view showing old text, and the block editor can't find the block.

## What Changes

- In the live view, a zoom hides every block outside the zoomed block in place, below a breadcrumb of the page and the block's parents, so the block editor, the selection and the redraws keep working on the page's one outline.
- The zoom follows its block as Neovim changes the page, such as when a block is added above it, and the address changes to the block's new position without a new history entry.
- In the block editor, `Mod+.` (`Alt+Right` off macOS) zooms into the edited block and the editor stays open at the same place. `Mod+,` (`Alt+Left`) zooms out to the zoomed block's parent, or to the whole page from a top-level block, and the editor moves to the end of the block that was zoomed, as Logseq 0.10.15's `zoom-in!` and `zoom-out!` do.
- A bullet click, a breadcrumb link, Back and Forward zoom the same way.
- The How To for the live view, the audit row for zooming, and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement for zooming into a block and out again.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js` and `live.css`: the zoom, its keys, and following the zoomed block through a redraw.
- `crates/logseq-gardener-sdk/src/site/outline.js`: hands the address's zoom to the live view when one runs. The published site's zoom stays as it is.
- A new browser check, `mise run live:zoom-browser-test`.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
