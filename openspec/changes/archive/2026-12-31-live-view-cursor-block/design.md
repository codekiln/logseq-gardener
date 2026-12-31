## Decision

When the person moves Neovim's cursor to another block of a page shown in the live view, Neovim sends `lsg.liveCursor` with the page's URI and the block's first line. The view passes the line to each browser on that page and remembers it for browsers that open the page later. The browser marks the block whose `data-lsg-line` is the largest one at or before the line with `block-highlight`, opens the collapsed blocks around it, and scrolls it to the middle of the window when its first line is off screen. The existing `live_follow` switch, `<leader>uV`, turns this off along with page following. Nothing here waits on codekiln.

## Context

[PR #2170](https://github.com/codekiln/logseq-gardener/pull/2170) built the channel from Neovim to the view: the command `lsg.liveFollow`, sent only by a Neovim that opened the view with `\V`, accepted only from the Neovim that pressed `\V` last, and passed to the site thread, which writes to each browser's event stream. The view already marks each block of a page's own outline with `data-lsg-line`, its first line in the text the page was drawn from, counted from 1.

Logseq 0.10.15 scrolls to a block and adds `block-highlight` to it, removing the class after four seconds ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/ui.cljs#L94-L108)). Its `common.css` colors `.block-highlight` with `--ls-block-highlight-color`. While the person edits a block, Logseq's editor box marks that block for as long as the person is in it.

## Goals / Non-Goals

**Goals:**

- On a long page, the block under Neovim's cursor stays on screen in the browser, and the person can see which block it is.
- Typing stays quick: Neovim sends nothing while the cursor stays in one block.
- One switch for following pages and following the cursor.

**Non-Goals:**

- The other direction: moving Neovim's cursor to a block clicked in the browser.
- Marking the column or the word under the cursor.
- Following the cursor of a Neovim that did not press `\V` last.

## Decisions

### Neovim sends the block's first line, and only when it changes

On `CursorMoved` and `CursorMovedI`, the plugin finds the block's first line by looking up from the cursor for a line that starts a block (`- ` or a lone `-` after any indent), and sends `lsg.liveCursor` only when that line differs from the last one sent for the buffer. The plugin returns at once while this Neovim has not opened the view, so a person who never presses `\V` pays one table lookup per cursor move. After `\V`, it looks for the block only in a buffer that `lsg lsp` serves, so a large log file or a terminal reads no lines, and in a page the look-up reads only the lines of the current block. A `- ` line inside a code fence can make the plugin send a line that starts no block; the browser maps it to the block around it, so the only cost is an extra message. Entering a buffer forgets the last line sent, so the browser hears the cursor after following a page.

Alternative considered: send every cursor line and let the server drop repeats. Rejected: the issue asks for no message per cursor move, and the plugin has the lines at hand.

Alternative considered: send the cursor line, not the block's first line. Rejected: the plugin would then send on every line change inside a long block, which tells the browser nothing new.

### The browser picks the block, so line numbers need no exact match

The browser marks the last block of the page's own outline whose `data-lsg-line` is at most the line sent. Blocks appear in source order, so that is the deepest block that holds the line. When Neovim sends the line of a block it just made before the view redraws the page, the browser first marks the block above, and marks the new block again after the redraw arrives, because it marks the remembered line after each update that changes blocks.

### The site thread remembers the line for each page

The site thread keeps the last line it heard for each page's file and sends it to a browser when that browser subscribes, after the browser's page is up to date. A browser that follows Neovim to a page loads it with a new event stream; without the remembered line it would wait for the next cursor move. Cursor lines in a batch of events go out after that batch's redraws, so a line for a new block reaches the browser after the block does. The thread forgets every line when following is turned off, which the plugin says with `lsg.liveCursor` and no arguments, and when another Neovim presses `\V`, so a page the browser opens then is not marked from an old line.

### Mark the block with `block-highlight` for as long as the cursor stays

The browser puts Logseq's class `block-highlight` on the block's `<li>` and leaves it there until the cursor moves to another block, as Logseq's editor box stays on the block being edited. Using Logseq's class name lets a garden's `custom.css` restyle it as it would in Logseq. The color is `var(--ls-block-highlight-color, var(--lsg-panel))`: Logseq's own variable when a garden sets it, else the theme's panel color, as Logseq falls back to a gray of its theme ([`common.css`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/common.css#L349-L354)). The block's child list gets the page's background, so the mark covers the block's own lines and not its children. Logseq's four-second highlight marks a jump to a block, not the block being edited, so it does not fit a mark that tracks the cursor.

### Open the collapsed blocks around the cursor's block

In Logseq the block being edited always shows, because a person can't edit inside a collapsed block. In Neovim the cursor can be inside a block whose parent has `collapsed:: true`, since Neovim's folds open on their own. The browser then opens each collapsed block around the cursor's block, in the browser only, and leaves the file's `collapsed::` properties alone. Trying the view on a podcast page of logseq-encode-garden showed why: its notes sit under collapsed "Transcript" blocks, and a hidden block can't be scrolled to.

### Scroll only when the block is off screen

The browser scrolls when the top of the block is above or below the window, and then puts the block's first line in the middle of the window. A block already on screen does not move, so moving the cursor among visible blocks keeps the page still. A redraw that rebuilds the marked block marks it again without scrolling, so a person who scrolled away to read while typing in Neovim keeps their place. While the person edits a block in the browser, cursor updates change nothing there. A page that just opened hears the cursor while it loads, so the browser scrolls once the load ends.

### One switch

The plugin sends `lsg.liveCursor` only while `live_follow` is on, so `<leader>uV`, "Live View Follows Neovim", turns off both kinds of following, as the issue asks. Turning the switch on sends the current page and then the cursor's block.

### Logseq parity rule

The cursor mark decides no page that `lsg` knows: it marks a block on a page the view already shows, so the page cases of `.claude/rules/logseq-parity.md` do not apply.

## Risks / Trade-offs

- [The browser and Neovim can disagree on line numbers for a moment while the person types, because the view redraws after Neovim's change.] → The browser marks the remembered line again after each redraw.
- [A tall block that holds the cursor near its end shows its top line in the middle of the window, and its end can be below the window.] → The block's first line is the name the view and plugins already use; following the exact line can come later if a person asks.
- [A person who reads another part of the page in the browser loses their place when they move Neovim's cursor to another block.] → `<leader>uV` turns following off; typing inside one block never scrolls the browser.

## Migration Plan

No migration. An older `lsg lsp` does not list `lsg.liveCursor`, and the plugin checks the command with `server.offers` before it sends.
