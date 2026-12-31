tags:: [[Diataxis/How-To]]
see-also:: [[lsg/How-To/Preview-a-Page-in-a-Browser]], [[lsg/Live-Web-View-Prototype]], [[lsg/Language-Server]]

- # How To See a Page Live in a Browser with the [[lsg/CLI]]
	- ## Overview
		- Press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]), for live **V**iew, on a page of a Logseq graph in LazyVim, and the page opens in your browser, drawn as `lsg publish` draws it. As you type in Neovim, the browser redraws the page, before you save, and marks the block your cursor is in. When you go to another page in Neovim, the browser goes there too. Click a block in the browser, change its text and press Enter, and the change goes into the Neovim buffer, unsaved, as if you had typed it there.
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
			- Some changes show only after you save, because other pages depend on them: a link to a page that has no file yet, a change to the page's properties or block ids, and a block that another page references or embeds. On a page that shows a query, and on today's journal when the garden has default queries, every change waits for a save. The browser keeps the last page it drew and says at the top why your change waits. Save with `:w`, and the browser draws the change.
			- The browser marks the block your cursor is in, as Logseq marks a block it jumps to, and scrolls to it when it is off screen, opening any collapsed block around it in the browser. The file keeps its `collapsed:: true`. On a long page, the block you are writing stays in view without scrolling the browser by hand. A block already on screen doesn't move, so the page stays still while you move among the blocks you can see.
		- ### 3. Edit a block in the browser
			- Click the text of a block, away from its links and buttons. A box opens with the block's Markdown, without its bullet and without its children.
			- Change the text and press Enter to send it, or Escape to leave the block as it was. Clicking elsewhere also closes the box without sending. Shift+Enter adds a line to the block.
			- The change goes into the Neovim buffer and stays unsaved, so `u` in Neovim undoes it and `:w` saves it. When it cannot land, for example because you typed in Neovim at the same moment or the page closed, the browser says so beside the block, and the buffer stays as it was.
		- ### 4. Follow links
			- Click a link, and the view shows the page it names. A page open in Neovim shows its buffer; any other page shows its file. You can edit only pages open in Neovim.
		- ### 5. Switch pages in Neovim
			- Go to another page in Neovim, by [`gd`]([[lsg/Keymap/gd]]) on a link, a picker or any other buffer switch, and the browser shows that page. You don't press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) again. Switching to a buffer that isn't a page of the garden, such as a terminal or the file explorer, leaves the browser where it is, and so does a block you are editing in the browser.
			- The browser's Back button returns to the page before.
			- To keep the browser on one page while you work elsewhere, press [`<Space>uV`]([[lsg/Keymap/Space-u-Shift-v]]) to turn following off, and again to turn it back on. Off, the browser also stops marking and scrolling to your cursor's block; turning it on brings the browser to the page and the block you are on. `live_follow = false` in `require("lsg").setup()` starts with it off.
			- When several Neovims share one `lsg lsp`, the browser follows the Neovim where you pressed [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) last. Press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) in another Neovim to make the browser follow that one.
	- ## Optional Steps
		- ### Open the live view from another editor
		  collapsed:: true
			- Any editor that runs `lsg lsp` can open the view: it sends the command `lsg.liveView` with the page's file URI as its argument, and opens the `url` in the answer.
			- To make the browser follow it, the editor sends the command `lsg.liveFollow` with a page's file URI each time the person enters that page, and `lsg.liveCursor` with the URI and the first line of the cursor's block, counted from 1, each time the cursor moves to another block. `lsg.liveCursor` with no arguments makes the view forget the cursor, as when following is turned off. The view follows only the editor that sent `lsg.liveView` last.
	- ## What the live view leaves out
		- The same as the preview: flashcards, offline reading and redirects from a page's old address.
		- In the browser you change a block's text. Adding, removing, moving and indenting blocks happens in Neovim.
	- ## Safety
		- The view listens only on `127.0.0.1` and answers only requests whose `Host` names that address and its port. It accepts an edit only with a random token that it writes into its own pages and that changes each time `lsg lsp` starts, so another web site cannot change your buffers.
