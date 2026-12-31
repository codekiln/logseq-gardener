tags:: [[Diataxis/How-To]]
see-also:: [[lsg/How-To/Preview-a-Page-in-a-Browser]], [[lsg/Live-Web-View-Prototype]], [[lsg/Language-Server]]

- # How To See a Page Live in a Browser with the [[lsg/CLI]]
	- ## Overview
		- Press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]), for live **V**iew, on a page of a Logseq graph in LazyVim, and the page opens in your browser, drawn as `lsg publish` draws it. As you type in Neovim, the browser redraws the page, before you save, and marks the block your cursor is in. When you go to another page in Neovim, the browser goes there too, and when you click a link in the browser, Neovim opens that page. Click a block in the browser and change its text, press Enter for a new block, Tab to indent it or `Cmd+Shift+Up` to move it, and each change goes into the Neovim buffer, unsaved, as if you had typed it there. Click a task's checkbox, and the task becomes `DONE` in the buffer the same way.
		- [`\v`]([[lsg/Keymap/Backslash-v]]), the preview, shows the file on disk and catches up after you save. Use [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) when you want the browser to follow your typing, and [`\v`]([[lsg/Keymap/Backslash-v]]) when you only want to see the saved page.
	- ## Prerequisites
		- `lsg` and its Neovim plugin, set up as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] describes, with `lsg lsp` attached to the page.
	- ## Main Steps
		- ### 1. Open the live view
			- Open a page of your garden in LazyVim and press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]), or run `:Lsg live`.
			- The first time, `lsg lsp` reads the whole garden for the view, so on a large garden the browser waits a few seconds before the page appears. Later pages open at once. The view stops when Neovim exits, and the browser then says it lost the connection.
		- ### 2. Type in Neovim
			- Each change you make shows in the browser without a save. The plugins that `:lsg/plugins` turns on, such as `page-maturity`, and the garden's own that `:lsg/live-plugins` lists run there and follow your typing too. [[lsg/How-To/Add-a-Site-Plugin]] says how to list your own. On a very long page it takes a moment longer, because `lsg` draws the whole page again.
			- While you type quickly, Neovim sends `lsg lsp` your changes at most once every 150 ms, its `debounce_text_changes` setting, so the browser can show a change up to 150 ms late.
			- A query on the page, and the default queries under today's journal, run again after each change, so their results follow what you type. On a large garden that takes a moment longer, and longest on the first change to a page with a query.
			- Some changes show only after you save, because other pages depend on them: a link to a page that has no file yet, a change to the page's properties or block ids, a block that another page references or embeds, a query from another page that the page's references or an embed show, and a query of the page in a block that another page's references show. The browser keeps the last page it drew and says at the top why your change waits. Save with `:w`, and the browser draws the change.
			- The browser marks the block your cursor is in, as Logseq marks a block it jumps to, and scrolls to it when it is off screen, opening any collapsed block around it in the browser. The file keeps its `collapsed:: true`. On a long page, the block you are writing stays in view without scrolling the browser by hand. A block already on screen doesn't move, so the page stays still while you move among the blocks you can see.
		- ### 3. Edit a block in the browser
			- Click the text of a block, away from its links and buttons. A box opens with the block's Markdown, without its bullet and without its children.
			- Change the text, then press Escape or click elsewhere, and the text goes into the block, as Logseq saves a block when you leave it. Shift+Enter adds a line to the block.
			- Write an outline as you would in Logseq. Enter splits the block at the cursor and opens the box on the new block: after the block's children, or as its first child when it has children showing. Tab indents the block, with its children, under the block above it, and Shift+Tab outdents it, as Tab and Shift+Tab do in Neovim. `Cmd+Shift+Up` and `Cmd+Shift+Down` move the block, with its children, above or below the block next to it, as Logseq does; off macOS the keys are `Alt+Shift+Up` and `Alt+Shift+Down`. A first or last child moves into the block before or after its parent, as [`Alt-k`]([[lsg/Keymap/Alt-k]]) and [`Alt-j`]([[lsg/Keymap/Alt-j]]) move it in Neovim. Wait for the new box to open before you type again.
			- Join and remove blocks as in Logseq. Backspace at the start of a block joins it to the end of the block above it, and on an empty block it removes the block. Delete at the end of a block, or before its `id::` line, joins the next block to it. The box opens on the joined block with the cursor at the join. Like Logseq, the browser refuses a join that would mix two blocks' children or move a block's grandchildren, and the box stays where it was. When the lower block has an `id::`, the joined block keeps that `id::`, so references to the lower block still find it.
			- The change goes into the Neovim buffer and stays unsaved, so `u` in Neovim undoes it and `:w` saves it. Each key you press in the browser is one undo step. When it cannot land, for example because you typed in Neovim at the same moment or the page closed, the browser says so beside the block, and the buffer stays as it was.
			- Click the checkbox before an open task, such as a `TODO`, `LATER`, `DOING`, `NOW` or `WAIT` task, to mark it `DONE`, and click a checked box to open the task again. The buffer changes as [`\d`]([[lsg/Keymap/Backslash-d]]) would change it, so a running `CLOCK:` line closes and a repeating task moves to its next date. A task in an embedded block, a block reference or a query result stays as it is in the browser; check it on its own page.
			- Click the arrow beside a block with children to fold or unfold it. The fold goes into the Neovim buffer as `collapsed:: true` on that block, or the line comes out, unsaved, as Neovim's fold keys write it, so the fold you set in the browser is the one Logseq and Neovim show next time. On a page that isn't open in Neovim, the arrow folds the block in the browser only. The blocks the browser opens to show your cursor's block stay as the file has them.
		- ### 4. Follow links
			- Click a link, and the view shows the page it names, and Neovim opens the page too, as [`gd`]([[lsg/Keymap/gd]]) would. The browser then draws the page from its buffer, so you can edit it from either side. [`<C-o>`]([[lsg/Keymap/Ctrl-o]]) in Neovim returns to the page before, and the browser's Back button takes the browser back to it.
			- A page with no file, such as a namespace, opens in Neovim as a new buffer at the file Logseq would create, as [`gd`]([[lsg/Keymap/gd]]) opens it. Nothing is written until you save.
			- With following off, as the next step says, a click moves only the browser, and Neovim stays where it is. The page then shows its file, and you can edit only pages open in Neovim.
		- ### 5. Switch pages in Neovim
			- Go to another page in Neovim, by [`gd`]([[lsg/Keymap/gd]]) on a link, a picker or any other buffer switch, and the browser shows that page. You don't press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) again. Switching to a buffer that isn't a page of the garden, such as a terminal or the file explorer, leaves the browser where it is, and so does a block you are editing in the browser.
			- The browser's Back button returns to the page before.
			- To keep the browser on one page while you work elsewhere, press [`<Space>uV`]([[lsg/Keymap/Space-u-Shift-v]]) to turn following off, and again to turn it back on. Off, the browser also stops marking and scrolling to your cursor's block, and a link you click in the browser no longer opens its page in Neovim; turning it on brings the browser to the page and the block you are on. `live_follow = false` in `require("lsg").setup()` starts with it off.
			- When several Neovims share one `lsg lsp`, the browser follows the Neovim where you pressed [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) last. Press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) in another Neovim to make the browser follow that one.
	- ## Optional Steps
		- ### Change how the view looks with your garden's `custom.css`
			- The view loads your garden's `logseq/custom.css` after `lsg`'s own styles, as Logseq does, so the rules you keep there for Logseq style the view too. Save the file, and the open page takes the new styles in place, without losing your place on the page.
			- `lsg` gives tasks the class names Logseq gives them, such as `done`, so this rule shows finished tasks without a line through them in Logseq and in the view:
				- ```css
				  .done { text-decoration: none }
				  ```
			- A rule that names other parts of Logseq's own page, such as its header, matches nothing in the view, because `lsg` draws the page with its own names.
			- The file must be a regular file, and neither it nor the `logseq/` folder may be a symbolic link. When the file breaks that rule, the view names the file and the problem at the top of the page until you fix it.
		- ### Open the live view from another editor
		  collapsed:: true
			- Any editor that runs `lsg lsp` can open the view: it sends the command `lsg.liveView` with the page's file URI as its argument, and opens the `url` in the answer.
			- To make the browser follow it, the editor sends the command `lsg.liveFollow` with a page's file URI each time the person enters that page, and `lsg.liveCursor` with the URI and the first line of the cursor's block, counted from 1, each time the cursor moves to another block. `lsg.liveCursor` with no arguments makes the view forget the cursor, as when following is turned off. The view follows only the editor that sent `lsg.liveView` last.
			- A link clicked in the browser reaches the editor that sent `lsg.liveView` last as `window/showDocument` with the page's file, while following is on. `lsg.liveView` with a second argument `{"follow": false}` starts with following off, `lsg.liveCursor` with no arguments turns it off, and `lsg.liveFollow`, with or without a URI, turns it on.
	- ## What the live view leaves out
		- The same as the preview: flashcards, offline reading and redirects from a page's old address.
		- In the browser you change a block's text, add, indent and fold blocks, and check off tasks. Removing and moving blocks happens in Neovim.
	- ## Safety
		- The view listens only on `127.0.0.1` and answers only requests whose `Host` names that address and its port. It accepts an edit only with a random token that it writes into its own pages and that changes each time `lsg lsp` starts, so another web site cannot change your buffers.
