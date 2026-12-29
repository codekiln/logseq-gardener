## ADDED Requirements

### Requirement: Show a linked image at its saved size

In a Logseq graph buffer, when snacks.nvim draws an image whose link is followed by a map with `:width`, such as `![photo](../assets/photo.png){:height 331, :width 397}`, the plugin SHALL ask snacks.nvim to draw the image that many pixels wide, as Logseq 0.10.15 sets the image's width from the saved `:width` ([`resizable-image`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L265-L300)). It SHALL turn the width into terminal columns the way snacks.nvim turns an image's own width into columns, so an image saved at half its own width shows at half the width snacks.nvim gives the image without a saved size. The image SHALL keep its proportions, and SHALL fit in the window. The saved width SHALL take the place of snacks.nvim's `doc.max_width` for that image. An image without a saved width SHALL show as snacks.nvim draws it now, and an image whose saved size is taken away SHALL go back to that size.

The saved size belongs to the link, not to a page, so the page cases that decide which pages `lsg` knows reduce to which buffer holds the link, as for [Show a linked image in the page](#requirement-show-a-linked-image-in-the-page). The Journals view follows the same rule.

#### Scenario: An image with a saved width

- **WHEN** `pages/Recipes.md` holds `- ![cake](../assets/cake.png){:height 200, :width 400}`, in a terminal that draws images
- **THEN** snacks.nvim draws `assets/cake.png` 400 pixels wide, in columns as snacks.nvim counts them

#### Scenario: A saved width wider than the window

- **WHEN** the saved width needs more columns than the window has
- **THEN** the image fits in the window's width

#### Scenario: A link with no saved size

- **WHEN** the link is `- ![cake](../assets/cake.png)`
- **THEN** snacks.nvim draws the image as its own settings allow

### Requirement: Resize the image under the cursor

In a Logseq graph buffer, `\+` SHALL make the image under the cursor a quarter wider, `\-` SHALL divide its width by the same 1.25, so `\-` after `\+` gives back the size, and `\=` SHALL take its saved size away. A count SHALL repeat `\+` and `\-`. The keys stand for Vim's `CTRL-W +`, `CTRL-W -` and `CTRL-W =`, which resize windows. `:Lsg resize +`, `:Lsg resize -` and `:Lsg resize =` SHALL do the same, and `:Lsg resize 400` SHALL make the image 400 pixels wide. Each SHALL keep the image's proportions and write the size through `lsg.resizeImage`, so the line holds `{:height H, :width W}` as Logseq writes it after a drag. Logseq has no key for this; a drag on the image's edge is its only way.

The image under the cursor SHALL be the image link the cursor is on, or else the first image link on the cursor's line. The size to grow or shrink from SHALL be the saved size when the link has one, and otherwise the size snacks.nvim draws the image at, in the same pixels. When the link has no saved size and snacks.nvim hasn't drawn the image, such as in a terminal that can't draw images, the plugin SHALL write nothing and say why. A line with no image link SHALL get a message that says so.

`\+` SHALL not grow an image past the width snacks.nvim can draw it at, its own size, and SHALL say so when the image is already that wide. The keys work in a buffer of a page or journal file. The Journals view's buffer has no file of its own, so there the plugin SHALL say to open the journal to resize the image.

#### Scenario: Grow an image with no saved size

- **WHEN** snacks.nvim draws `![cake](../assets/cake.png)` 40 columns wide in a terminal whose columns are 10 pixels wide at a scale of 1, and the cursor is on the link
- **AND** the reader presses `\+`
- **THEN** the line becomes `![cake](../assets/cake.png){:height H, :width 500}`, with `H` the drawn height in the same pixels times 1.25

#### Scenario: Shrink an image with a saved size

- **WHEN** the line is `![cake](../assets/cake.png){:height 400, :width 500}` and the reader presses `\-`
- **THEN** the line becomes `![cake](../assets/cake.png){:height 320, :width 400}`

#### Scenario: Set a width

- **WHEN** the line is `![cake](../assets/cake.png){:height 400, :width 500}` and the reader runs `:Lsg resize 250`
- **THEN** the line becomes `![cake](../assets/cake.png){:height 200, :width 250}`

#### Scenario: Back to the image's own size

- **WHEN** the line is `![cake](../assets/cake.png){:height 400, :width 500}` and the reader presses `\=`
- **THEN** the line becomes `![cake](../assets/cake.png)`

#### Scenario: An image that isn't drawn

- **WHEN** the terminal can't draw images, the line is `![cake](../assets/cake.png)` and the reader presses `\+`
- **THEN** the line stays the same and a message says the image's size is unknown until snacks.nvim draws it
