alias:: [[Logseq-Folder-Structure]]
tags:: [[Diataxis/Explanation]]

- # Logseq Folder Structure
	- A [[Logseq/Graph]] in [[Logseq/Original]] is a plain folder of [[Logseq/Markdown]] files. Logseq creates these folders inside it:
		- ```text
		  your-graph/
		    pages/              one Markdown file per page
		    journals/           one Markdown file per day, such as 2026_12_24.md
		    assets/             images and other files that pages embed
		    logseq/config.edn   the graph's settings
		    logseq/custom.css   optional styles for the Logseq app
		  ```
	- `logseq/config.edn` is the file that marks a folder as a graph. It also sets things such as the journal title format and the file name format of new pages.
	- A page named `lsg/CLI` lives in `pages/lsg___CLI.md`. When `config.edn` sets `:file/name-format :triple-lowbar`, as a new graph does, Logseq writes the `/` of a namespace as three underscores in the file name.
	- Because the whole graph is files in folders, Git can track it, and tools such as `grep` and Neovim can read it without Logseq running.
