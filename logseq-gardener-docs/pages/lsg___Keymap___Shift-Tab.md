tags:: [[Diataxis/Explanation]]

- # Keymap `Shift-Tab`
	- Moves the block under the cursor one level out, with its children, in Insert or Normal mode, and every selected block in Visual mode. With `:editor/logical-outdenting? true` in `logseq/config.edn`, the block moves after its parent's other children, as in Logseq. The move comes from `lsg lsp`, which moves blocks the same way for Shift+Tab in the live view.
	- **Remember it:** The same key as in Logseq.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]
