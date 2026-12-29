tags:: [[Diataxis/Explanation]]

- # Keymap `\qe`
	- Opens the blocks that the query on the cursor's block matches in a buffer of their own, so you can edit them, as Logseq lets you edit a query's results in place. Each result shows under a line with its page and the blocks above it, followed by its own lines and its children's. `:w` saves each result you changed to its page. Nothing is saved when you changed a title line, or when a page changed after the buffer showed it, such as with an unsaved edit in the page's own buffer. Enter opens the page at the line under the cursor. A query for pages has no blocks to edit, and the key says so. `:Lsg query edit` does the same.
	- **Remember it:** **q**uery **e**dit.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]]
