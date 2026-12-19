tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Block]], [[lsg/Graph]]

- # Logseq Markdown
	- Logseq saves each page and journal of a [[lsg/Graph]] as a Markdown file, and writes the file as an outline: every line of text is a [[lsg/Block]] that starts with `- `.
	- In Logseq's Markdown, a tab indents a child block under its parent. Each level of nesting adds one tab.
		- ```text
		  - A parent block
		  	- A child block, one tab in
		  		- A grandchild block, two tabs in
		  - The next parent block
		  ```
	- Logseq's Markdown adds a few forms of its own to ordinary Markdown:
		- `[[Page Name]]` links a page, and following the link makes the page if it doesn't exist yet.
		- `key:: value` on a line under a block's first line is a property of that block, such as `collapsed:: true`, which starts the block folded.
		- `((id))` refers to another block by its id.
	- [[lsg/Ref/Logseq Compatibility/Page Outline]] compares the outline on lsg's published site with the outline in Logseq's app.
