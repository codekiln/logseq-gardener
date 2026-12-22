tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Local-Leader]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Keymap
	- A keymap is a key, or a short sequence of keys, that runs an action in Neovim. `gd` is a keymap: press `g`, then `d`, and Neovim goes to the definition of the thing under the cursor. `\jj` is a keymap of three keys that opens today's journal.
	- LazyVim uses the word in its documentation and its `keymaps.lua` file. When you forget a keymap, press `<Space>sk` and type part of what it does, or press the first key and read the menu that which-key opens.
	- ## A page for each keymap
		- Each keymap in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] has a page under this one, such as [[lsg/Keymap/gr]]. The page says what the keymap does, how to remember it, where it comes from and which lesson covers it. A lesson links a keymap to its page where the keymap comes back after the lesson that introduced it, so you can look it up from where you are. On this page in Neovim, `\h` lists them all, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]].
		- To find a key's page, write each symbol and each capital letter of the key as a word, with a hyphen between the parts: `<Space>` is Space, `\` is Backslash, `[` and `]` are LeftBracket and RightBracket, `/` is Slash, a capital letter is Shift and the letter, and `Ctrl-o` stays Ctrl-o. Logseq writes `\`, `<` and `:` into a file name as codes such as `%5C`, which would give a page named `\u` a file name and a web address that don't match it, and Logseq reads `zc` and `zC` as one page name:
			- `\u` is [[lsg/Keymap/Backslash-u]]
			- `<Space>sk` is [[lsg/Keymap/Space-sk]]
			- `zC` is [[lsg/Keymap/z-Shift-c]]
			- `]q` is [[lsg/Keymap/RightBracket-q]]
		- A command such as `:Lsg unlinked` has no page of its own. The page of the keymap that runs it names the command.
