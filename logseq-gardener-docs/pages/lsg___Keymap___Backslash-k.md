tags:: [[Diataxis/Explanation]]

- # Keymap `\k`
	- Searches the text of every block in the graph as you type, as Logseq's search box does. Each row shows a block's text with your words highlighted, then its page and the blocks above it. The blocks of the page you're on come first, and Enter opens the page at the block. `:Lsg blocks` does the same, and `:Lsg blocks roof paint` starts with those words typed.
	- A block matches when its text holds every word you type, on any of its lines. The properties Logseq hides, such as `id::`, don't match.
	- **Remember it:** Logseq opens its search box with `mod+k`.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]
