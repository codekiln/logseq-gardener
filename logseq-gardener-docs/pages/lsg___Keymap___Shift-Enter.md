tags:: [[Diataxis/Explanation]]

- # Keymap `Shift-Enter`
	- In Insert mode, starts a new line in the block you are typing in, lined up with the block's text, as Shift+Enter does in Logseq. Text after the cursor moves to the new line. In the completion menu, in a code block and above the first block, it acts as Enter.
	- In document mode, which [`<Space>uO`]([[lsg/Keymap/Space-u-Shift-o]]) turns on, Shift-Enter and Enter trade places, as in Logseq: Shift-Enter starts a new block and Enter adds a line. `:shortcut/doc-mode-enter-for-new-block? true` in `logseq/config.edn` keeps them as they are outside document mode.
	- **Remember it:** The same key as in Logseq: Enter starts a new block, and Shift keeps you in the block you are in.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Ref/Neovim-Cheat-Sheet]]. Some terminals send Shift-Enter as Enter; in those, press [`Alt-Enter`]([[lsg/Keymap/Alt-Enter]]) instead.
