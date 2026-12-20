tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], [[lsg/Architecture]]

- # Rendering in Neovim
	- In Neovim, `lsg` draws no Markdown. A Markdown renderer, such as [render-markdown.nvim](https://github.com/MeanderingProgrammer/render-markdown.nvim) from LazyVim's Markdown extra, draws headings, tables and code blocks. `lsg lsp` supplies what only Logseq means, such as page links, block references, embeds, queries and properties, through the language server protocol.
	- ## Where a display problem belongs
		- Open the same text in a plain `.md` file outside any garden. If the problem shows there too, it belongs to the renderer and gets fixed in the renderer. If it shows only with Logseq syntax, it belongs to `lsg`.
		- `lsg` uses standard language server features, such as hover, go to definition, references, completion and rename, so the same meaning reaches every editor that speaks the protocol, not only Neovim.
	- ## Why `lsg` has no renderer of its own
		- A renderer covers tables, headings, code blocks, wrapping and concealed text, and the Markdown renderers for Neovim already do that work. A renderer inside `lsg` would repeat that work for Neovim alone, and LazyVim users already have one installed.
		- When a renderer has a bug that Logseq gardens hit often, the fix goes to the renderer, with a plain Markdown example that shows the bug.
	- ## Example: table borders in nested blocks
		- In LazyVim, a table in a nested Logseq block shows its top and bottom borders a few columns left of its rows. Logseq indents blocks with tabs. render-markdown.nvim pads a table's borders by the number of characters before the table, and a tab is one character but spans more than one screen column. A tab-indented table under a list item in a plain `.md` file shows the same shift, so the bug belongs to the renderer.
		- A fix with a test is on the `fix/table-border-tab-indent` branch of [codekiln/render-markdown.nvim](https://github.com/codekiln/render-markdown.nvim). [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] shows how to load that branch until render-markdown.nvim releases a fix.
