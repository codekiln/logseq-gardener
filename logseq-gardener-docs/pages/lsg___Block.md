tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Graph]]

- # Block
	- A block is one bullet of a Logseq page: a line that starts with `- `, together with the blocks indented under it. Every page and journal in a [[lsg/Graph]] is a list of blocks.
		- ```text
		  - A block
		  	- A child block, indented one tab under its parent
		  - The next block
		  ```
	- Logseq indents with one tab per level. Moving a block, such as nesting it with [`Tab`]([[lsg/Keymap/Tab]]), moves its child blocks with it. A block can carry properties, `key:: value` lines under its first line, and an id that other blocks refer to as `((id))`.
