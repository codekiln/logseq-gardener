tags:: [[Diataxis/Explanation]]

- # Keymap `\D`
	- Deletes the page you're on, as Logseq's Delete page does. It first asks Logseq's question, "Are you sure you want to delete this page and its file?", and on Yes moves the page's file to `logseq/.recycle/`, takes the page out of the favorites, opens the home page and closes the buffer. Links to the page stay, so the page lives on as a page with no file. To take a delete back, move the file out of `logseq/.recycle/`. A page with unsaved changes is refused until you save or undo them. `:Lsg delete` does the same.
	- **Remember it:** **D**elete, with Shift for the bigger step. Lower-case [`\d`]([[lsg/Keymap/Backslash-d]]) marks a task done.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Ref/Neovim-Cheat-Sheet]]
