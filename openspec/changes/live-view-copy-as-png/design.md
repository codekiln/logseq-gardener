**Decision:** The browser draws the PNG itself, with no library. It copies the block's element and its children, writes each element's computed style onto the copy, puts the copy in an SVG `<foreignObject>`, draws that SVG on a canvas and saves the canvas as PNG. `lsg lsp` is not involved, and the site loads nothing new. PNG appears only when the dialog opens from a block's bullet menu, as Logseq shows it only for one block.

## Context

Logseq 0.10.15's `export-blocks` ([`export.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/export.cljs)) shows a PNG button when it exports one block from the block menu: the block menu passes `[block-id]`, and the selection menu passes a sequence, which hides the button. `get-image-blob` draws the element `[blockid='…']`, the block with its children, with `html2canvas` at scale 1, on `--ls-primary-background-color` or a transparent background, and calls `canvas.toBlob(…, "image/png")`. The dialog shows the image in place of the text box, with one checkbox, Transparent background, which starts unchecked each time. Copy to clipboard writes a `ClipboardItem` of type `image/png`, and Save to file saves `logseq_<time>.png`.

The live view's export dialog ([PR #2405](https://github.com/codekiln/logseq-gardener/pull/2405)) asks `lsg lsp` for Text, OPML and HTML. The site loads no third-party script.

## Goals / Non-Goals

**Goals:**

- The PNG button, preview, checkbox and buttons act like Logseq's.
- The image looks like the block on the page, in the page's theme.

**Non-Goals:**

- PNG for a whole page or a whiteboard, which Logseq exports from the page menu and the whiteboard the live view doesn't have.
- An image drawn at the screen's pixel density: Logseq draws blocks at scale 1, and so does the live view.

## Decisions

### Draw with an SVG `foreignObject`, not `html2canvas`

`html2canvas` is a large library that re-implements CSS layout. Bundling it would add the site's first third-party script to every live page for one menu item. A browser can already draw HTML: an SVG image may hold HTML inside `<foreignObject>`, and a canvas can draw that image. The image can't use the page's style sheets, so each element of the copy gets its computed style written as an inline style, and the `::before` and `::after` of each element, such as a bullet's dot, become a `<style>` rule for that element. The result matches the page closely, because the browser that drew the page also draws the copy.

A picture inside the block, such as an asset, would be missing, since an SVG image loads nothing. The drawing fetches each `<img>` of the page's own site and writes it into the copy as a `data:` address. An image from another site that doesn't allow it is left out rather than failing the export; Logseq's `html2canvas` with `allowTaint` fails the whole export in that case.

Fonts need the same care. A garden's `custom.css` can load a theme with web fonts, as logseq-encode-garden's does, and the SVG image can't load them. The drawing reads the page's `@font-face` rules for the font families the block uses, fetching the text of a style sheet from another site, whose rules the page's script can't read, and writes each font file in as a `data:` address. The browser loads those fonts after the image, so the canvas draws the image again until three drawings in a row match, and for at least half a second when the image carries fonts.

### Draw the block as the page shows it

The copy keeps what the page shows: a collapsed block's children stay hidden. The live view's own highlights, of the selection and of the block under Neovim's cursor, come off while the drawing reads the page's styles, so the picture shows the block, not the live view's state. An open block editor closes when the bullet menu opens, so it never reaches the picture.

### Only from the bullet menu

Logseq hides PNG when the dialog exports a selection, even a selection of one block. The live view passes the menu's kind to the dialog and shows PNG only for the bullet menu.

### Transparent background starts unchecked

Logseq resets the checkbox each time PNG is chosen and doesn't store it. The live view does the same. While the image is drawn, the preview is hidden and the dialog says Drawing…, as Logseq shows its loading mark. Without it, the background is the page's `--lsg-background`, the live view's name for Logseq's `--ls-primary-background-color`.

### Logseq parity rule

The image draws a block the view already shows, and decides no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [A browser may refuse to save a canvas that drew a `foreignObject`.] → Chromium allows it for an SVG with no outside resources, which is why the drawing writes in pictures and fonts; the browser check runs in Chromium, and Firefox and Safari are untested. If saving fails, the dialog says the image could not be drawn, and the other formats still work.
- [A CSS background picture, such as one a theme sets with `background-image`, draws blank.] → Blocks rarely carry one; it can be written in the way pictures are if a garden needs it.
- [A web font whose site refuses the fetch.] → The text falls back to the next font in the family's list, and the export still works.
- [Large web fonts make the image slow to draw.] → Only the families the block uses are written in, and the drawing runs once per format or checkbox change.
