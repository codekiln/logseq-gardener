tags:: [[Diataxis/Reference]]
see-also:: [[lsg/Ref/Logseq-Desktop-in-Neovim]], [[lsg/Ref/Neovim-Cheat-Sheet]], [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]

- # Help
	- Find what you do with Logseq Desktop 0.10.15's help menu in the table below, and that row gives the command that does the same in LazyVim with `lsg`. Logseq's help menu opens from the `?` button at the bottom right of the window ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)).
	- ## Features
		- | Feature | Logseq Desktop | Neovim with lsg | Status | Learn it |
		  | --- | --- | --- | --- | --- |
		  | Open the handbook | The help menu's Handbook opens Logseq's guide to the app in a panel beside the page ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)). | `:Lsg tutorial` opens the LazyVim Logseq book, and `:Lsg tutorial 05` a lesson by number. `:vertical Lsg tutorial 05` opens the lesson on the right, beside the page. The book opens from a copy in Neovim's data folder, so `:Lazy update` still updates the plugin, and folds and notes you add stay except on lines a new release changes. | Works | [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] |
		  | Read the documentation | The help menu's Documentation opens Logseq's documentation site in a browser ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)). | `:Lsg tutorial` opens the book in a copy of the whole documentation graph, so `\p` there opens any of its pages, such as [[lsg/Ref/Neovim-Cheat-Sheet]]. | Works | [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]] |
		  | Look up a key or command | The help menu's Keyboard shortcuts lists Logseq's keys ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L801-L812)). | `:help lsg` opens the plugin's help, with an entry for each `:Lsg` subcommand, key and setup option: `:help :Lsg-tutorial`, `:help lsg-\jj`, `:help lsg-option-fold`. Each key's entry says how to remember it and gives its name in the `keys` option. | Works | [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] |
	- ## Gaps and plans
		- None. `:Lsg tutorial` opens the book in place of Logseq's handbook, `\p` in the book opens the documentation's pages, and `:help lsg` answers what each key and command does.
