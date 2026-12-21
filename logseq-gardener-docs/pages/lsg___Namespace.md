tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Graph]], [[lsg/Block]]
alias:: [[Namespace]]

- # Namespace
	- A namespace groups pages under a parent page by putting slashes in their names. [[Foods/Fruits/Apple]] is a page in the namespace [[Foods/Fruits]], which is itself in the namespace [[Foods]]. Logseq shows a namespace's pages as a tree on the parent's page.
	- Logseq saves a namespaced page in a file whose name has `___` where the page name has `/`, so [[Foods/Fruits/Apple]] is the file `pages/Foods___Fruits___Apple.md`. Those file names keep a namespace's pages next to each other when you list the folder, as "Why Logseq" on [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] shows.
	- The `___` comes from `:file/name-format :triple-lowbar` in the [[lsg/Graph]]'s `logseq/config.edn`. A parent such as [[Foods]] is a page even when it has no file of its own.
