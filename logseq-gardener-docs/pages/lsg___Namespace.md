tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Graph]], [[lsg/Block]]

- # Namespace
	- A namespace groups pages under a parent page by putting slashes in their names. [[Foods/Fruits/Apple]] is a page in the namespace [[Foods/Fruits]], which is itself in the namespace [[Foods]]. Logseq shows a namespace's pages as a tree on the parent's page.
	- Logseq saves a namespaced page with `___` where the name has `/`, so [[Foods/Fruits/Apple]] is the file `pages/Foods___Fruits___Apple.md`. Pages in the same namespace sort next to each other when you list the folder:
		- ```text
		  pages/
		    Foods___Fruits___Apple.md
		    Foods___Fruits___Banana.md
		  ```
	- The `___` comes from `:file/name-format :triple-lowbar` in the [[lsg/Graph]]'s `logseq/config.edn`. A parent such as [[Foods]] is a page even when it has no file of its own.
