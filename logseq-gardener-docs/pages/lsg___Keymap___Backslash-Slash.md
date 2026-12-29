tags:: [[Diataxis/Explanation]]

- # Keymap `\/`
	- Searches the text of the page you're on and of every page under it in its namespace. With a count, `\/` drops that many parts from the end of the page's name, so `1\/` searches the page one level up and every page under it. `:Lsg search` does the same.
	- On a journal, `\/` searches the text of every journal of that month, `1\/` of that year and `2\/` of every journal. `:Lsg search 2026-12` searches the journals of December 2026, and takes a year, a day, or two of them joined by `..`, such as `2026-11..2026-12`.
	- **Remember it:** `/` starts a search in Vim, and `/` joins the parts of a namespaced name.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]
