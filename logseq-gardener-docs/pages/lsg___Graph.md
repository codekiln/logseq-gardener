tags:: [[Diataxis/Explanation]]
alias:: [[Logseq/Graph]]
see-also:: [[lsg/Block]], [[lsg/Journal]]

- # Graph
	- A Logseq graph is a folder of notes. Logseq calls it a graph because its pages link to each other, and the pages and their links form a graph in the mathematical sense, one you can follow from page to page.
	- The folder looks like this:
		- ```text
		  your-graph/
		    logseq/config.edn   the graph's settings; its presence marks the folder as a graph
		    pages/              one Markdown file per page
		    journals/           one Markdown file per day
		  ```
	- Each file in `pages/` and `journals/` is an outline of [[lsg/Block]]s. `lsg` finds the graph a file belongs to by looking for `logseq/config.edn` in the file's folder and the folders above it.
