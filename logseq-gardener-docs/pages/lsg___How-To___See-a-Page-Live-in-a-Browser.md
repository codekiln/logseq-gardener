tags:: [[Diataxis/How-To]]
see-also:: [[lsg/How-To/Preview-a-Page-in-a-Browser]], [[lsg/Live-Web-View-Prototype]], [[lsg/Language-Server]]

- # How To See a Page Live in a Browser with the [[lsg/CLI]]
	- ## Overview
		- Press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]), for live **V**iew, on a page of a Logseq graph in LazyVim, and the page opens in your browser, drawn as `lsg publish` draws it. As you type in Neovim, the browser redraws the page, before you save. Click a block in the browser, change its text and press Enter, and the change goes into the Neovim buffer, unsaved, as if you had typed it there.
		- [`\v`]([[lsg/Keymap/Backslash-v]]), the preview, shows the file on disk and catches up after you save. Use [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) when you want the browser to follow your typing, and [`\v`]([[lsg/Keymap/Backslash-v]]) when you only want to see the saved page.
	- ## Prerequisites
		- `lsg` and its Neovim plugin, set up as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] describes, with `lsg lsp` attached to the page.
	- ## Main Steps
		- ### 1. Open the live view
			- Open a page of your garden in LazyVim and press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]), or run `:Lsg live`.
			- The first time, `lsg lsp` reads the whole garden for the view, so on a large garden the browser waits a few seconds before the page appears. Later pages open at once. The view stops when Neovim exits, and the browser then says it lost the connection.
		- ### 2. Type in Neovim
			- Each change you make shows in the browser without a save. On a very long page it takes a moment longer, because `lsg` draws the whole page again.
			- While you type quickly, Neovim sends `lsg lsp` your changes at most once every 150 ms, its `debounce_text_changes` setting, so the browser can show a change up to 150 ms late.
			- Some changes show only after you save, because other pages depend on them: a link to a page that has no file yet, a change to the page's properties or block ids, and a block that another page references or embeds. On a page that shows a query, and on today's journal when the garden has default queries, every change waits for a save. The browser keeps the last page it drew and says at the top why your change waits. Save with `:w`, and the browser draws the change.
		- ### 3. Edit a block in the browser
			- Click the text of a block, away from its links and buttons. A box opens with the block's Markdown, without its bullet and without its children.
			- Change the text and press Enter to send it, or Escape to leave the block as it was. Clicking elsewhere also closes the box without sending. Shift+Enter adds a line to the block.
			- The change goes into the Neovim buffer and stays unsaved, so `u` in Neovim undoes it and `:w` saves it. When it cannot land, for example because you typed in Neovim at the same moment or the page closed, the browser says so beside the block, and the buffer stays as it was.
		- ### 4. Follow links
			- Click a link, and the view shows the page it names. A page open in Neovim shows its buffer; any other page shows its file. You can edit only pages open in Neovim.
	- ## Optional Steps
		- ### Open the live view from another editor
		  collapsed:: true
			- Any editor that runs `lsg lsp` can open the view: it sends the command `lsg.liveView` with the page's file URI as its argument, and opens the `url` in the answer.
	- ## What the live view leaves out
		- The same as the preview: flashcards, offline reading and redirects from a page's old address.
		- A garden's own site plugins, from `--plugin` manifests. The plugins that ship with `lsg`, which `:lsg/plugins` turns on, run in the live view and follow your typing. [Issue #2140 · Load a garden's own site plugins in the live view](https://github.com/codekiln/logseq-gardener/issues/2140) tracks the rest.
		- The browser does not follow Neovim's cursor or the buffer you switch to; press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) again on the page you want.
		- In the browser you change a block's text. Adding, removing, moving and indenting blocks happens in Neovim.
	- ## Safety
		- The view listens only on `127.0.0.1` and answers only requests whose `Host` names that address and its port. It accepts an edit only with a random token that it writes into its own pages and that changes each time `lsg lsp` starts, so another web site cannot change your buffers.
