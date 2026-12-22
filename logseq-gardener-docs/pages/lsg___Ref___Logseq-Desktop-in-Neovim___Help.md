tags:: [[Diataxis/Reference]]
see-also:: [[lsg/Ref/Logseq-Desktop-in-Neovim]], [[lsg/Ref/Neovim-Cheat-Sheet]], [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]

- # Help
	- Find what you do with Logseq Desktop 0.10.15's help menu in the table below, and that row gives the command that does the same in LazyVim with `lsg`. Logseq's help menu opens from the `?` button at the bottom right of the window ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)).
	- ## Features
		- | Feature | Logseq Desktop | Neovim with lsg | Status | Learn it |
		  | --- | --- | --- | --- | --- |
		  | Open the handbook | The help menu's Handbook opens Logseq's guide to the app in a panel beside the page ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)). | `:Lsg tutorial` opens the LazyVim Logseq book, and `:Lsg tutorial 05` a lesson by number. `:vertical Lsg tutorial 05` opens the lesson on the right, beside the page. The book opens from a copy in Neovim's data folder, so folds and notes you add stay, and `:Lazy update` still updates the plugin. | Works | [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] |
		  | Read the documentation | The help menu's Documentation opens Logseq's documentation site in a browser ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)). | The book that `:Lsg tutorial` opens is a page of the whole documentation graph, so `\p` there opens any page of the documentation, such as [[lsg/Ref/Neovim-Cheat-Sheet]]. | Works | [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]] |
	- ## Gaps and plans
		- Neovim does what Logseq's handbook and documentation do. A help page for `:help lsg` is planned in [Issue #1197 · Take the lsg tutorial inside Neovim with :Tutor lsg, and find it from :help lsg](https://github.com/codekiln/logseq-gardener/issues/1197).
