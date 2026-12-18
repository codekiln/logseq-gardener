tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Keymap]], [[lsg/Ref/Neovim Cheat Sheet]]

- # Local Leader
	- The local leader is the key that starts the [[lsg/Keymap]]s for one kind of file. In LazyVim it is `\`. LazyVim's own keymaps start with the leader, `<Space>`, and work in every file; keymaps that start with `\` exist only in the files they belong to.
	- In a Logseq [[lsg/Graph]], `lsg`'s plugin puts its keymaps under `\`: journals under `\j`, pages under `\p`, tasks under `\t`. Press `\` in a page and wait a moment, and a menu named `logseq` lists them. In a file outside a graph, `\` opens no `logseq` menu.
	- Neovim calls the key `maplocalleader`, and `:help maplocalleader` explains it.
