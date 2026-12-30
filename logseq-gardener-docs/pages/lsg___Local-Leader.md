tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Keymap]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Local Leader
	- The local leader is the key that starts the [[lsg/Keymap]]s for one kind of file. In LazyVim it is `\`. Many of LazyVim's keymaps start with the leader, `<Space>`, and work in every file. A keymap that starts with `\` works only in the kind of file that defines it.
	- In a Logseq [[lsg/Graph]], `lsg`'s plugin puts its keymaps under `\`: journals under `\j`, pages under [`\p`]([[lsg/Keymap/Backslash-p]]), tasks under [`\t`]([[lsg/Keymap/Backslash-t]]). Press `\` in a page and wait a moment, and a menu named `logseq` lists them. In a file outside a graph, `\` opens no `logseq` menu.
	- Neovim calls the key `maplocalleader`, and `:help maplocalleader` explains it.
