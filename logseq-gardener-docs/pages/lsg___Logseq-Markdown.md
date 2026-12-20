tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Block]], [[lsg/Graph]]

- # Logseq Markdown
	- Logseq saves each page and journal of a [[lsg/Graph]] as a Markdown file written as an outline. Each [[lsg/Block]] starts on a line that begins with `- `, and its text can continue onto the lines below it, lined up with the text after the dash.
	- In Logseq's Markdown, a tab indents a child block under its parent. Each level of nesting adds one tab.
	- A line of `key:: value` is a property, not a block. Under a block's first line, it belongs to that block. At the top of the file, before the first `- `, it belongs to the page, and Logseq shows it above the outline.
		- ```text
		  tags:: [[Recipes]]
		
		  - A parent block
		    whose text continues on a second line
		    collapsed:: true
		  	- A child block, one tab in
		  		- A grandchild block, two tabs in
		  - The next parent block
		  ```
		- In this file, `tags:: [[Recipes]]` is a property of the page. `collapsed:: true` is a property of the parent block and starts it folded. The parent block has two lines of text and one child block.
	- Logseq's Markdown also adds `[[Page Name]]`, which links a page and makes the page if it doesn't exist yet, and `((id))`, which refers to another block by its id.
	- Logseq 0.10.15 reads the text before the first `- ` line as the page's properties in [`deps/graph-parser/src/logseq/graph_parser/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L515-L550). [[lsg/Ref/Logseq-Compatibility/Page-Outline]] compares the outline on lsg's published site with the outline in Logseq's app.
