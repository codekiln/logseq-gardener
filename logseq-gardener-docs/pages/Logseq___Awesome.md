tags:: [[Diataxis/Explanation]]

- # What makes [[Logseq]] awesome?
	- ## Taxonomies for Knowledge
		- I like Logseq because it's opinionated and still flexible. Its [[Markdown/Flavor]] has two separate levels of hierarchy: namespaces, which organize the pages, and blocks, which organize the thoughts inside each page. Hierarchies are good for organizing taxonomies of knowledge.
		- ### [[Namespace]]s for the structure around each page
			- The highest level of hierarchy is _in the namespaces and page names_. Each Logseq page can be part of a [[Namespace]], and a slash separates the parts of a namespace. If you create the pages [[Foods/Fruits/Apple]] and [[Foods/Fruits/Banana]] in Logseq, it saves them as `./pages/Foods___Fruits___{Apple,Banana}.md`. When you list the folder, they sort next to each other, with the parent page [[Foods/Fruits]] right above them and a sibling such as [[Foods/Fruits/Cherry]] beside them. This graph has those pages, so you can open each one:
				- ```text
				  pages/
				    Foods___Fruits.md
				    Foods___Fruits___Apple.md
				    Foods___Fruits___Banana.md
				    Foods___Fruits___Cherry.md
				  ```
		- ### [[lsg/Block]]s for the structure inside each page
			- The second level of hierarchy is _inside each page, in its bullets_. At the heart of Logseq is the [[lsg/Block]]: a Markdown list item that can contain any Markdown and can have child blocks. A page can have several top-level blocks, each with children, grandchildren and so on.
			- [Markdown](https://daringfireball.net/projects/markdown/) was created to solve a problem: how can a text file be easy to read as it is, in a terminal or a file viewer, and still become the HTML of a web page? Like more typical [[Markdown/Flavor]]s, [[lsg/Logseq-Markdown]] is easy to read as plain text. But Logseq Flavored Markdown encourages you to go deeper, nesting thoughts further than you would in regular Markdown.
			- One thing I appreciate about Logseq Flavored Markdown is that I can mirror heading levels with indent levels, so the plain text shows the hierarchy of the page at a glance. Beyond headings, I can nest thoughts as deeply as I like, to show that one statement belongs to another. A reader can see that a thought sits "under" another one.
			- Here is the example page [[Foods/Fruits/Apple]] as text, with headings added. Each variety is nested under "Varieties I've tried", and each note about a variety is nested under that variety. The smoothie note is about apples in general, so it sits at the top level:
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
		- If you keep your knowledge in Notion or Google Docs, those services will always have a reason to lock you in and charge you a subscription. I love that with Logseq, my knowledge doesn't live in a cloud service that's trying to manipulate me. I want my knowledge stored in files on my own computers, so I can use it with the rich, decades-long legacy of Unix filesystem tools such as `grep` and `git`.
		- If I want to make my notes available from my own server, the files are all I need. I don't need a special backup solution either: any backup that works with files works with my garden.
	- ## Progressive Enhancement
		- Keeping knowledge in a [[Logseq/Graph]] as files makes it future-proof. If Logseq, or even this `lsg` project, is abandoned and stops getting security updates, I can still read the information in the files and edit them with a tool like Vim.
		- At the same time, some things are only possible in a richer interface. While Logseq or `lsg` is around, they can turn the same files into something interactive, such as flashcards to review ([[lsg/How-To/Review-Flashcards-in-Neovim]]) or a [[Diagram/Mermaid]] diagram drawn from its source.
	- ## Share your knowledge as a webpage
		- You can publish the files of your knowledge garden to the web and share them with others, using the [[lsg/Static-Publishing]] workflow. A GitHub Actions workflow can run `lsg publish` to build a static site and deploy it to GitHub Pages or any other static host.
		- The published site is read-only. `lsg` isn't currently designed to let people edit a graph on the web; you keep editing the files on your computer and publish again to share the changes.
