tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], [[lsg/Architecture]]

- # Rendering in Neovim
	- In Neovim, a Markdown renderer, such as [render-markdown.nvim](https://github.com/MeanderingProgrammer/render-markdown.nvim) from LazyVim's Markdown extra, draws headings, tables and code blocks. `lsg` draws none of these. `lsg lsp` supplies what only Logseq means, such as page links, block references, embeds, queries and properties, and `lsg`'s plugin draws the few Logseq things that a Markdown renderer doesn't know:
		- the block and children of each block embed, `{{embed ((id))}}`, under the embed's line, as lines on the screen that aren't in the file. [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]] shows one, and the `embeds` option in step 4 of [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] turns them off;
		- Logseq's yellow background on highlighted text, `^^text^^` or `==text==`, which the `highlight` option in step 4 of [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] turns off;
		- the page's full name on the window's top line while you scroll, which [[lsg/Keymap/Space-u-Shift-b]] turns off and on.
	- ## Where a display problem belongs
		- Open the same text in a plain `.md` file outside any garden. If the problem shows there too, it belongs to the renderer and gets fixed in the renderer. If it shows only with Logseq syntax, it belongs to `lsg`.
	- ## What reaches every editor
		- Most of what `lsg` shows comes from standard language server features, so every editor that speaks the protocol gets it, not only Neovim:
			- hover, go to definition, references, completion and rename;
			- colours for Logseq syntax, such as page links, tags and task markers, and the line through a finished task, from semantic tokens. [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]] shows the line through a task;
			- a referenced block's first line after each `((id))`, and how long a task ran, from inlay hints. Step 14 of [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] explains both;
			- the number of pages under a namespace page, from a code lens. [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]] shows it;
			- one fold per block, from folding ranges. [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]] folds and unfolds blocks.
		- Neovim leaves inlay hints and code lenses off until something turns them on. `lsg`'s plugin turns them on in a Logseq graph.
		- The things the plugin draws need the plugin. Block embeds come from `lsg/blockEmbeds`, a request only `lsg`'s plugin sends, so another editor shows the embedded block's first line after the embed instead, as it does for a block reference. Highlighted text reaches another editor as a string token, in that editor's string colour. The plugin also writes `collapsed:: true` when a fold key closes a block, which another editor doesn't do.
	- ## Why `lsg` has no renderer of its own
		- A renderer covers tables, headings, code blocks, wrapping and concealed text, and the Markdown renderers for Neovim already do that work. A renderer inside `lsg` would repeat that work for Neovim alone, and LazyVim users already have one installed.
		- When a renderer has a bug that Logseq gardens hit often, the fix goes to the renderer, with a plain Markdown example that shows the bug.
	- ## Example: table borders in nested blocks
		- In LazyVim, a table in a nested Logseq block shows its top and bottom borders a few columns left of its rows. Logseq indents blocks with tabs. render-markdown.nvim pads a table's borders by the number of characters before the table, and a tab is one character but spans more than one screen column. A tab-indented table under a list item in a plain `.md` file shows the same shift, so the bug belongs to the renderer.
		- A fix with a test is on the `fix/table-border-tab-indent` branch of [codekiln/render-markdown.nvim](https://github.com/codekiln/render-markdown.nvim). [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] shows how to load that branch until render-markdown.nvim releases a fix.
