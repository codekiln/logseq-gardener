tags:: [[Diataxis/Reference]]
see-also:: [[lsg/Ref/Logseq-Desktop-in-Neovim]], [[lsg/Ref/Neovim-Cheat-Sheet]], [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]

- # Help
	- Find what you do with Logseq Desktop 0.10.15's help menu in the table below, and that row gives the command that does the same in LazyVim with `lsg`. Logseq's help menu opens from the `?` button at the bottom right of the window ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)).
	- ## Features
		- | Feature | Logseq Desktop | Neovim with lsg | Status | Learn it |
		  | --- | --- | --- | --- | --- |
		  | Open the handbook | The help menu's Handbook opens Logseq's guide to the app in a panel beside the page ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)). | `:Lsg tutorial` opens the LazyVim Logseq book, and `:Lsg tutorial 05` a lesson by number. `:vertical Lsg tutorial 05` opens the lesson on the right, beside the page. The book opens from a copy in Neovim's data folder, so `:Lazy update` still updates the plugin, and folds and notes you add stay except on lines a new release changes. | Works | [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] |
		  | Read the documentation | The help menu's Documentation opens Logseq's documentation site in a browser ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)). | `:Lsg tutorial` opens the book in a copy of the whole documentation graph, so `\p` there opens any of its pages, such as [[lsg/Ref/Neovim-Cheat-Sheet]]. | Works | [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]] |
	- ## Gaps and plans
		- `:Lsg tutorial` opens the book in place of Logseq's handbook, and `\p` in the book opens the documentation's pages. A help page for `:help lsg` is planned in [Issue #1197 · Take the lsg tutorial inside Neovim with :Tutor lsg, and find it from :help lsg](https://github.com/codekiln/logseq-gardener/issues/1197).
