## Context

Logseq 0.10.15 wraps each image in a resizable box ([`resizable-image`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L265-L300)). The box's width comes from the `:width` saved after the link, in CSS pixels. When a drag ends, [`resize-image!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1836-L1844) merges the new `{:width … :height …}` into the link's map and writes the map with `pr-str`, so the file holds `![image.png](../assets/image_1742292361076_0.png){:height 331, :width 397}`. In logseq-encode-garden, each of the 102 image links with a map has both keys, height first, as `rg -o '!\[[^]]*\]\([^)]*\)\{[^}]*\}' pages journals` lists them on 2026-12-29.

[PR #1829](https://github.com/codekiln/logseq-gardener/pull/1829) draws linked images through snacks.nvim's image module. snacks.nvim makes one placement for each image. A placement's size comes from its options `width`, `max_width`, `height` and `max_height`, copied from `Snacks.image.config.doc`, and it calls the option `on_update_pre(placement)` before each redraw. snacks.nvim turns an image's own pixels into columns as `pixels × scale ÷ cell_width`, where `scale` is its guess of the screen's pixel density, and never draws an image larger than that.

lsdoc, the parser `lsg` uses, reads the `{…}` after a link as the link's `metadata` and includes it in the link's span.

## Goals / Non-Goals

**Goals:**

- An image with a saved width shows at that width relative to its own size, as in Logseq.
- A LazyVim user can resize an image with keys, and the file then holds what Logseq would write.

**Non-Goals:**

- Drawing an image larger than its own size. snacks.nvim fits an image in the space it is given and never enlarges it, so a saved width wider than the image shows the image at its own width. Logseq would stretch it. `\+` stops at the image's own width, so a press always changes what the reader sees.
- Resizing in the Journals view. Its buffer has no file of its own, so the server can't place an edit there; the keys say to open the journal.
- Dragging with the mouse. Terminals report no drag on an image.

## Decisions

- **Set each placement's size in `on_update_pre`.** `lsg` wraps `Snacks.image.config.doc.on_update_pre`, as it wraps `resolve`, keeping the reader's own function. For a placement in a graph buffer, it reads the `{…}` right after the placement's range. With a `:width`, it sets the placement's `width` and `max_width` to `width × scale ÷ cell_width` columns, at most the window's width, and lets the height reach the window's height so the width decides the size. Without one, it puts back the values from `doc`. Alternative: a snacks.nvim placement of `lsg`'s own for each image would duplicate snacks.nvim's search, conceal and cleanup.
- **The width alone decides the shown size.** Logseq sets only the box's width from the map; snacks.nvim keeps the image's proportions, so the saved height adds nothing.
- **Write the size in `lsg lsp`, compute it in the plugin.** [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md) puts a write to the file in a server command, so `lsg.resizeImage` finds the image with lsdoc, merges the size and sends the edit. The plugin knows what the server doesn't: how many columns snacks.nvim drew the image in. So the plugin works out the new width and height and passes them; the server only writes. The plugin passes the start of the image link it chose, so both pick the same image.
- **Merge as `resize-image!` does.** Keys already in the map keep their place and get the new value; `:height` and `:width` go at the end when missing, height first. The map is written as `pr-str` prints it, with `, ` between pairs. Other values are kept as written.
- **Keys `\+`, `\-` and `\=`, after Vim's `CTRL-W +`, `CTRL-W -` and `CTRL-W =`.** A LazyVim user who resizes windows with those keys finds the same signs under the local leader. Each `\+` multiplies the width by 1.25 and each `\-` divides it by 1.25, so `\-` after `\+` gives back the width, up to rounding. Logseq has no key, so there's none to match. `:Lsg resize` takes the same signs or a width, for a reader who knows the width they want.
- **Refuse a map lsg can't read.** lsdoc, like Logseq's parser, ends the map at the first `}`, so a map holding another map, such as `{:a {:b 1}, :width 3}`, can't be read whole. Logseq's own resize would write over the part it read and leave the rest after the new map; `lsg.resizeImage` refuses instead, so no key is lost.
- **Start from the saved size, or else from the drawn size.** Logseq's drag starts from the box on screen. Without a saved size, the plugin turns the placement's columns and rows back into pixels with the same `scale` and cell size, so the first `\+` grows the image from what the reader sees.

## Risks / Trade-offs

- [snacks.nvim renames `on_update_pre` or the placement fields] → the plugin checks each before it uses it; without them images show as they do today, and the resize keys say the size is unknown. `tests/nvim/images.lua` checks the calls lsg makes against a stand-in for snacks.nvim, and `mise run nvim:try --lua` against the snacks.nvim LazyVim pins.
- [The plugin's image search on a line is a Lua pattern, the server's is lsdoc] → the plugin only chooses which image and its start; the server refuses a position that isn't an image, and the plugin shows that message.
- [WezTerm, where snacks.nvim draws images in a floating window instead of in the page] → that window has its own `on_update_pre`, so the image there shows at snacks.nvim's size. The resize keys still work from a saved size.
- [The drawn size is rounded to whole cells] → the first resize of an image without a saved size can differ from its proportions by up to a cell; later resizes scale the saved width and height together.

## Open Questions

None.
