tags:: [[Diataxis/Explanation]]

- # Keymap `\L`
	- Opens the page's linked references in a split below it, as Logseq lists them below a page: each block that links the page, grouped by page, journals first, under its parent blocks and with all its children. You change a block there, and `:w` saves each block you changed to its own page. `:w` saves nothing and says why when a title line changed, or when a page changed elsewhere since the split showed it. `Enter` opens the page of the line under the cursor at that line. When a window already shows the split, `\L` moves the cursor there. `:Lsg linked` does the same. [`gr`]([[lsg/Keymap/gr]]) still lists each place in LazyVim's picker.
	- **Remember it:** **L**inked references. It's a capital because [`\l`]([[lsg/Keymap/Backslash-l]]) is the link menu, and it pairs with [`\u`]([[lsg/Keymap/Backslash-u]]) for unlinked references.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]]
