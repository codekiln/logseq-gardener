tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/How To/Edit a Logseq Graph in Neovim]], [[lsg/Ref/Neovim Cheat Sheet]], [[lsg/Tutorial/Neovim/Follow Links Between Pages]]

- # LazyVim Logseq for Ambitious Developers
	- ## What This Is
		- logseq-gardener is a Neovim plugin that works with LazyVim. It lets you keep a knowledge garden, notes you write, link and rearrange over years, in the format of Logseq before 1.0, the file-based 0.10 versions.
		- This short book helps you learn knowledge gardening in Logseq's format, in the LazyVim you use every day and in your own [[lsg/Graph]]. I wrote it for someone who knows Vim, and ideally Neovim or LazyVim, but may be new to Logseq or to keeping a garden. The plugin's keymaps come in as the way to do each practice in LazyVim. You finish the first session in an afternoon.
	- ## Why Logseq
		- I like Logseq because it's opinionated and still flexible. Every page has the same shape, and what goes in it is up to you. The shape is a hierarchy, and hierarchies are excellent for organizing what you know.
		- The first hierarchy is in page names. A [[lsg/Namespace]] puts pages under a parent with slashes, as in `[[Foods/Fruits/Apple]]` and `[[Foods/Fruits/Banana]]`. Logseq saves those two pages as `pages/Foods___Fruits___{Apple,Banana}.md`, so when you list the folder, related pages sort next to each other:
			- ```text
			  pages/
			    Foods___Fruits___Apple.md
			    Foods___Fruits___Banana.md
			  ```
		- This documentation graph works the same way. Its how-to pages are all named `lsg/How To/…`, so their files sit together in `pages/`, ahead of `lsg/Journal`, a page outside that namespace:
			- ```text
			  pages/
			    lsg___How To___Rotate the Release App Key.md
			    lsg___How To___Run a Release.md
			    lsg___How To___Set Up Release Automation.md
			    lsg___How To___Update Dependencies.md
			    lsg___How To___Use the Rust SDK.md
			    lsg___Journal.md
			  ```
		- The second hierarchy is inside each page. At the heart of Logseq is the [[lsg/Block]]: a Markdown list item that can contain any Markdown and can have child blocks. A page can have several top-level blocks, each with children, grandchildren and so on.
		- What I love most is how [[lsg/Logseq-Markdown]] reads as plain text. Markdown looks like tidy, readable web content in a browser, and unlike raw HTML, it reads just as well as a text file. In Logseq's Markdown, a thought I nest under another is indented under it in the file, so I see at a glance which thought belongs to which, in Neovim as much as in Logseq. Here is the start of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Capture-and-Nest-a-Thought]], a lesson of this book, as text, without its prerequisites and the instructions under each step. Each section heading is a block, and what belongs to that section is nested under it:
			- ```text
			  - # Tutorial: Capture and Nest a Thought
			  	- ## What You'll Create
			  		- Today's [[lsg/Journal]] in your graph, with a thought written as a [[lsg/Block]] and a second thought nested under it.
			  	- ## Learning Goals
			  		- You'll jump to today's journal from anywhere in your graph, so a passing thought gets written down before it's gone.
			  		- You'll find any keymap you've forgotten by describing what you want to do, so you never have to memorize a list.
			  		- You'll shape your thoughts into an outline as you type, nesting one idea under another the way Logseq does.
			  	- ## Steps
			  		- ### 1. Open today's journal
			  		- ### 2. Find a keymap you forgot
			  		- ### 3. Write a thought
			  		- ### 4. Start the next block and nest it
			  		- ### 5. Save the journal
			  ```
	- ## Why You'd Care
		- Your garden is a folder of Markdown files that read well wherever you open them: as text in your editor, in Logseq's app, or as a website that `lsg publish` makes from it. You can search them with `grep`, track them with Git, and read them without Logseq.
	- ## Why Neovim
		- Because Logseq saves plain text, you can read and change every page directly, with the Vim editing you already know. logseq-gardener adds what you'd miss from Logseq's app. LazyVim's usual keymaps work on links: `gd` opens a linked page, `K` previews it in a pop-up window, and `gr` lists the pages that link to it. When you type `[[`, Neovim offers the names of the pages in your graph. Those keymaps work because a [[lsg/Language-Server]] reads every page of your graph, the way one reads the files of a program.
	- ## Read the Lessons Beside Your Editor
		- I read each lesson in a LazyVim split beside the page I'm editing, so the step and the screen it describes are both in view:
			- ```text
			  ┌──────────────────────────────┬──────────────────────────────┐
			  │ your page or today's journal │ the lesson (winfixbuf)       │
			  │                              │                              │
			  │   2026_12_17.md              │ ### 1. Open today's journal  │
			  │ 1   -                        │ Press \ and wait a moment... │
			  │                              │                              │
			  │ do the steps here            │ Ctrl-w l to read the lesson, │
			  │                              │ Ctrl-w h to come back        │
			  └──────────────────────────────┴──────────────────────────────┘
			  ```
		- The lessons are pages of this repository's `logseq-gardener-docs` folder, so you need a clone of [codekiln/logseq-gardener](https://github.com/codekiln/logseq-gardener). With a page of your graph open, open a lesson on the right and fix it there:
			- ```text
			  :vsplit ~/path/to/logseq-gardener/logseq-gardener-docs/pages/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___02-Capture-and-Nest-a-Thought.md
			  :setlocal winfixbuf
			  ```
		- `:vsplit` (Vim) opens the file in a new window on the right. `:setlocal winfixbuf` (Neovim) keeps that window on the lesson: a command that would put another page in it fails with `E1513: Cannot switch buffer` instead. Press `Ctrl-w h` (Vim) to go back to your page, and `Ctrl-w l` to read the lesson. Each window keeps its own cursor, so you come back to the same place in both.
		- Do the steps with the cursor in your page's window. I tried the lessons' keymaps from the lesson window: `\jj` failed there with `E1513`, because it would have replaced the lesson, and `gd`, `Ctrl-o` and `<Space><Space>` changed nothing. From your page's window, all of them work as the lessons describe. In the lesson window, `za` (Vim) opens a collapsed answer.
		- If you'd rather not split, read the lessons on this site in a browser window beside the terminal, and switch windows with your desktop's keys. Click a collapsed answer to open it. Lesson 01 has to be read that way, because it installs the plugin.
	- ## Start Here
		- If `lsg`'s plugin is already in your LazyVim, open a page in your graph, run `:Lsg status`, and press `<Space>snl` to read the whole answer. If it names your graph's folder, start at [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Capture-and-Nest-a-Thought]].
		- Otherwise, start at the first lesson.
		- If you have no Logseq graph yet, or you'd rather keep the lessons' blocks out of yours, the first lesson ends with an optional section that sets up a practice copy of this documentation graph.
	- ## The First Session
		- Read these in order. Each ends with a result you can see and a few questions to answer from memory.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]]: add the plugin to your LazyVim, open a page of your graph, and check that the server reads it.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Capture-and-Nest-a-Thought]]: open today's journal, write a thought, and nest a second thought under it.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-Link-a-Page-Follow-It-and-Come-Back]]: complete a link to an existing page, link a page that does not exist yet, read it, follow it, list what links to it, write the files and check them.
		- After that, [[lsg/Tutorial/Neovim/Follow Links Between Pages]] goes further through the documentation graph, and [[lsg/Ref/Neovim Cheat Sheet]] is the page to keep open beside Neovim.
	- ## How The Keymaps Are Grouped
		- A [[lsg/Keymap]] is a key or a short sequence of keys that runs an action, such as `gd` or `\jj`. The lessons' keymaps come from three places, and once you know the place, you can guess what a keymap does.
			- LazyVim's own keymaps work in a graph as they do in code. `gd` goes to a definition, `K` reads the thing under the cursor, `gr` lists references, `<Space>cr` renames. A link's page is its definition.
			- `\` is LazyVim's [[lsg/Local-Leader]], which starts the keymaps of one kind of file. In a Logseq graph, `\` opens a menu named `logseq` that lists every keymap the plugin adds: journals under `\j`, pages under `\p`, tasks under `\t`.
			- Logseq's outline keys are the ones Logseq uses: Enter for the next [[lsg/Block]], `Tab` to nest and `Shift-Tab` to lift out.
		- When a keymap slips your mind, press `\` and read the menu, or press `<Space>sk` and type part of what it does. Finding it again takes a few seconds, and it sticks better than one looked up in a list.
	- ## Where This Is Checked
		- Each lesson's keymaps and on-screen results were run in LazyVim in a terminal, in a profile and graph made for the run. The first session also runs as a headless check in `mise run nvim:lazyvim-check`, which fails when a lesson's step stops working.
	- ## Clean Up
		- The notes you write are in your graph, to keep or delete like any other. To take the plugin out of LazyVim, delete `lua/plugins/logseq-gardener.lua` and run `:Lazy clean`.
		- If you made the practice graph in the first lesson, delete it when you finish:
		  collapsed:: true
			- ```sh
			  rm -rf ~/lsg-practice
			  ```
	- ## About the Title
		- The working title borrows the idea, not the text, of [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) by Dusty Phillips, which helped me learn LazyVim by explaining each key carefully. This book is separate and unaffiliated, and the prose is original. [[lsg/LazyVim-Logseq-Book-Plan]] lists what the book borrows in method.
