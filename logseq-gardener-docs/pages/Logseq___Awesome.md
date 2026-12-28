tags:: [[Diataxis/Explanation]]

- # What makes [[Logseq]] awesome?
	- ## Taxonomies for Knowledge
		- I like Logseq because it's opinionated and still flexible. It's a [[Markdown/Flavor]] that has two separate levels of hierarchies: namespaces and blocks. Hierarchies are good for organizing taxonomies of knowledge. 
		- ### [[Namespace]]s for the structure around each page
			- The highest level of hierarchy is _in the namespaces and page names_. Each logseq page is part of a [[Namespace]]. A slash separates namespace components. In Logseq, if you create pages at [[Foods/Fruits/Apple]] and [[Foods/Fruits/Banana]], then on the filesystem, those pages will be at `./pages/Foods___Fruits___{Apple,Banana}.md`, so when you list the folder, they sort next to each other, with the parent page [[Foods/Fruits]] right above them and a sibling such as [[Foods/Fruits/Cherry]] beside them. This graph has those pages, so you can open each one:
				- ```text
					pages/
						Foods___Fruits.md
						Foods___Fruits___Apple.md
						Foods___Fruits___Banana.md
						Foods___Fruits___Cherry.md
					```
		- ### [[lsg/Block]]s are in the structure inside the pages
			- The second level of hierarchy is _inside of each page's bullets/blocks_. At the heart of Logseq is the [[lsg/Block]]: a Markdown list item that can contain any Markdown and can have child blocks. A page can have several top-level blocks, each with children, grandchildren and so on. Markdown was originally created to solve a problem: how can we make a text file syntax that is very understandable and readable in a file viewer, and yet have it represent the accessible content of a webpage's HTML?  Markdown was designed to make HTML documents more beautiful to read from a command line. 
		- Like more typical [[Markdown/Flavor]]s, [[lsg/Logseq-Markdown]] is easy to read as plain text. But Logseq Flavored Markdown encourages one to go deeper, "nesting" thoughts deeper than in regular markdown. One of the things I appreciate about Logseq Flavored Markdown is that I can mirror heading levels with indent levels, which makes the plain-text version visually reflect the hierarchy of the document. In addition to nesting headings, I can nest thoughts arbitrarily deep in order to imply a sort of ownership between one statement and another. This enables the writer to express that a thought is "under" another thought in a way the reader can easily visualize.  Here is an example page [[Foods/Fruits/Apple]] as text. Each variety is nested under "Varieties I've tried", and each note about a variety is nested under that variety:
			- ```text
			  tags:: [[lsg/Example]]

			  - This page is an example for [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], showing blocks nested under blocks.
			  - ## Varieties I've tried
			  	- ### Honeycrisp
			  		- Sweet and crisp, for eating raw
			  	- ### Granny Smith
			  		- Tart, for baking
			  - Goes well with [[Foods/Fruits/Banana]] in a smoothie
			  ```
	- ## Plain text files = ownership
		- If you keep your knowledge in Notion or Google Docs, those services will always be incentivized to lock you in and make you pay a subscription fee. I love Logseq is that my knowledge doesn't exist in some cloud service that's trying to manipulate me. I want my knowledge to be stored in files on my computers, so I can use them with the rich, 50+ year legacy of unix-based filesystem tools like `grep` and `git`.  If I want to make them available from my own server, I can do that easily with the files; I don't need a custom backup solution; any backup solution that works with files will work.
	- ## Progressive Enhancement
		- Keeping knowledge in a [[Logseq/Graph]] as files is great because it's futureproof. If Logseq or even this very project `lsg` project gets abandoned for any reason and no longer receives security updates, then it's relatively straightforward to still use the information in the files and use tools like vim to edit them. At the same time, there are some things that are only possible in a rich web interface, and if Logseq or `lsg` are available, we can make UIs that turn those files into something interactive, such as a flashcard editor ([[lsg/How-To/Review-Flashcards-in-Neovim]]) or a [[Diagram/Mermaid]] viewer.
	- ## Share your knowledge as a webpage
		- The files that comprise your knowledge garden can be published to the web for you to share with others using the [[lsg/Static-Publishing]] workflow. GitHub actions can call `lsg publish` to create a static site that can be deployed to GitHub Pages or any static hosting provider. Note: `lsg` is not currently designed to serve a logseq graph on the web in a read-write way, only in a way that lets you read a file that's edited on your computer.
