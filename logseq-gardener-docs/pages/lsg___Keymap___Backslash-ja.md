tags:: [[Diataxis/Explanation]]

- # Keymap `\ja`
	- Shows today's journal and the ones before it, newest first, one after another, as Logseq's Journals view does. Each journal ends with its linked references, each the whole block that names the day, with its children. You write in each journal's lines, and `:w` saves each journal you changed to its own file. When `logseq/config.edn` names a journal template, today's journal with no file or an empty one shows the template's blocks, and `:w` saves them. The view shows more journals each time its last line comes into view. `<CR>` opens the journal or page of the line under the cursor at that line. [`K`]([[lsg/Keymap/Shift-k]]), [`gd`]([[lsg/Keymap/gd]]) and [`gr`]([[lsg/Keymap/gr]]) on a link, a tag or a block reference work as they do in a page. [`]j`]([[lsg/Keymap/RightBracket-j]]) and [`[j`]([[lsg/Keymap/LeftBracket-j]]) move between the journals in the view. `:Lsg journals` does the same.
	- **Remember it:** **j**ournals, **a**ll.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]
