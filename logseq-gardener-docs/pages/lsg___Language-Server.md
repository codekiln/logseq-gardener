tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Keymap]], [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]]

- # Language Server
	- logseq-gardener reaches Neovim in two parts: a plugin and a language server.
	- The plugin is Lua code that runs inside Neovim. It adds logseq-gardener's [[lsg/Keymap]]s, such as [`\jj`]([[lsg/Keymap/Backslash-jj]]), its `:Lsg` commands and its settings, and it starts the language server when you open a page of a [[lsg/Graph]].
	- The language server, `lsg lsp`, is a separate program. It reads every page of the graph and answers Neovim's questions about it: which page names complete after `[[`, where [`gd`]([[lsg/Keymap/gd]]) goes, what [`K`]([[lsg/Keymap/Shift-k]]) shows and which pages [`gr`]([[lsg/Keymap/gr]]) lists. Neovim asks those questions through its [built-in LSP client](https://neovim.io/doc/user/lsp.html), in the [Language Server Protocol](https://microsoft.github.io/language-server-protocol/), just as it asks a language server about the files of a program. So [LazyVim's LSP keymaps](https://www.lazyvim.org/keymaps#lsp) work on a graph as they do on code.
	- When completion, [`gd`]([[lsg/Keymap/gd]]), [`K`]([[lsg/Keymap/Shift-k]]) or [`gr`]([[lsg/Keymap/gr]]) does nothing in a graph, the language server is the part to check. `:Lsg status` says whether it's running and which graph it read.
