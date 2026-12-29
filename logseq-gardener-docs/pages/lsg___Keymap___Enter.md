tags:: [[Diataxis/Explanation]]

- # Keymap Enter
	- In Insert mode, starts a new block on the next line with `- `, as Enter does in Logseq. In Normal mode on the line of a `{{query}}` or of `#+BEGIN_QUERY`, picks one of the results shown under the query and opens its page at the block, as a click on a result does in Logseq.
	- While the completion menu is open, Enter picks the entry instead. In Normal mode on any other line, or on a query with no results, Enter moves to the start of the next line, as in Vim, and the Journals view keeps its own Enter.
	- In document mode, which [`<Space>uO`]([[lsg/Keymap/Space-u-Shift-o]]) turns on, Enter adds a line to the block and [`Shift-Enter`]([[lsg/Keymap/Shift-Enter]]) starts a new block, as in Logseq. `:shortcut/doc-mode-enter-for-new-block? true` in `logseq/config.edn` keeps Enter starting a new block.
	- **Remember it:** The same key as in Logseq.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]], and for a query's results, [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]], step 7
