tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Local-Leader]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Keymap
	- A keymap is a key, or a short sequence of keys, that runs an action in Neovim. [`gd`]([[lsg/Keymap/gd]]) is a keymap: press `g`, then `d`, and Neovim goes to the definition of the thing under the cursor. [`\jj`]([[lsg/Keymap/Backslash-jj]]) is a keymap of three keys that opens today's journal.
	- LazyVim uses the word in its documentation and its `keymaps.lua` file. When you forget a keymap, press [`<Space>sk`]([[lsg/Keymap/Space-sk]]) and type part of what it does, or press the first key and read the menu that which-key opens.
	- ## A page for each keymap
		- Each keymap a lesson of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] is about, and each one logseq-gardener adds, has a page under this one, such as [[lsg/Keymap/gr]]. A Vim key a lesson only uses on the way, such as `G` or `Ctrl-w c`, has no page; Vim's `:help` explains it. The page says what the keymap does, how to remember it, where it comes from and which lesson covers it. A lesson links a keymap to its page where the keymap comes back after the lesson that introduced it, so you can look it up from where you are. The rest of these docs, such as the How-To guides, the reference pages and the journals, link each key they name to its page, so in Neovim you can press [`gd`]([[lsg/Keymap/gd]]) on the key to read about it. On this page in Neovim, [`\h`]([[lsg/Keymap/Backslash-h]]) lists them all, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]].
		- To find a key's page, write each symbol and each capital letter of the key as a word, with a hyphen between the parts: `<Space>` is Space, `\` is Backslash, `[` and `]` are LeftBracket and RightBracket, `/` is Slash, a capital letter is Shift and the letter, and [`Ctrl-o`]([[lsg/Keymap/Ctrl-o]]) stays Ctrl-o:
			- `\u` is [[lsg/Keymap/Backslash-u]]
			- `<Space>sk` is [[lsg/Keymap/Space-sk]]
			- `zC` is [[lsg/Keymap/z-Shift-c]]
			- `]q` is [[lsg/Keymap/RightBracket-q]]
		- The names spell keys out because Logseq ignores letter case in a page name and changes some symbols in a file name. [`zc`]([[lsg/Keymap/zc]]) and [`zC`]([[lsg/Keymap/z-Shift-c]]) would be one page. Logseq would save a page named [`\u`]([[lsg/Keymap/Backslash-u]]) as `%5Cu.md`, so its file name and its web address would stop matching its name.
		- A command such as `:Lsg unlinked` has no page of its own. The page of the keymap that runs it names the command.
