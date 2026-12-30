tags:: [[Diataxis/Explanation]]

- # Keymap `<Space>uO`
	- Turns document mode on or off, as Logseq's `t d` does. Document mode hides each block's `- ` so the page reads as prose. The line under the cursor and a closed fold keep their bullets, and the file doesn't change.
	- While document mode is on, Enter in Insert mode adds a line to the block and [`Shift-Enter`]([[lsg/Keymap/Shift-Enter]]) starts a new block, as in Logseq, so you can write paragraphs without a bullet for each line. To keep Enter starting a new block, set `:shortcut/doc-mode-enter-for-new-block? true` in `logseq/config.edn`.
	- **Remember it:** **O** for **O**utline, as in [`iO`]([[lsg/Keymap/i-Shift-o]]): document mode hides the outline's bullets. It sits in LazyVim's `<Space>u` group of switches, where `d` and `D` were taken.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], in the list of switches.
