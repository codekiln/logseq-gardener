## ADDED Requirements

### Requirement: Copy a block as a PNG image from the export dialog

When Copy / Export as.. opens from a block's bullet menu, the export dialog SHALL show a PNG button after HTML, as `export-blocks` in Logseq 0.10.15's [`export.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/export.cljs) does for one block. When it opens from the selection menu, the dialog SHALL leave PNG out, as Logseq does for a selection.

PNG SHALL show, in place of the text box, a preview of the block and its children as the page draws them, at one image pixel for each CSS pixel, on the page's background color, with a Transparent background checkbox that starts unchecked each time PNG is chosen. While the image is drawn, the dialog SHALL hide the preview and say so. Checking it SHALL draw the image again with a transparent background. The image SHALL leave out the live view's selection highlight. The text options SHALL be hidden while PNG is chosen.

Copy to clipboard SHALL put the image on the clipboard as `image/png`, and Save to file SHALL save it as a `.png` file named as the other formats' files are. When the browser can't draw the image, the dialog SHALL say so.

The image draws a block the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Copy a block as an image

- **WHEN** the person opens Copy / Export as.. from the bullet menu of `- a` with the child `- c`, and chooses PNG
- **THEN** the dialog shows a PNG preview of `a` and `c` on the page's background, and Copy to clipboard puts an `image/png` on the clipboard

#### Scenario: Transparent background

- **WHEN** PNG is chosen and the person checks Transparent background
- **THEN** the preview is drawn again, and its pixels outside the text are transparent

#### Scenario: No PNG for a selection

- **WHEN** the person selects blocks and opens Copy / Export as.. from the selection menu
- **THEN** the dialog shows Text, OPML and HTML, and no PNG
