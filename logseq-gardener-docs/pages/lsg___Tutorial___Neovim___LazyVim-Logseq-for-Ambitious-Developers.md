tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # LazyVim Logseq for Ambitious Developers
	- ## What This Is
		- logseq-gardener is a Neovim plugin that works with LazyVim. It lets you keep a knowledge garden, notes you write, link and rearrange over years, in the format of Logseq before 1.0, the file-based 0.10 versions.
		- This short book helps you learn knowledge gardening in Logseq's format, in the LazyVim you use every day and in your own [[lsg/Graph]]. I wrote it for someone who knows Vim, and ideally Neovim or LazyVim, but may be new to Logseq or to keeping a garden. Each lesson takes one thing people do in a garden, such as writing today's journal or linking one page to another, and shows the keymaps that do it in LazyVim. You finish the first session in an afternoon.
	- ## Why Logseq
		- I like Logseq because it's opinionated and still flexible. Every page has the same shape, and what goes in it is up to you. The shape is a hierarchy, and hierarchies are excellent for organizing what you know.
		- The first hierarchy is in page names. A [[lsg/Namespace]] puts pages under a parent with slashes, as in [[Foods/Fruits/Apple]] and [[Foods/Fruits/Banana]]. Logseq saves those pages as `pages/Foods___Fruits___{Apple,Banana}.md`, so when you list the folder, they sort next to each other, with the parent page [[Foods/Fruits]] right above them and a sibling such as [[Foods/Fruits/Cherry]] beside them. This graph has those pages, so you can open each one:
			- ```text
			  pages/
			    Foods___Fruits.md
			    Foods___Fruits___Apple.md
			    Foods___Fruits___Banana.md
			    Foods___Fruits___Cherry.md
			  ```
		- The second hierarchy is inside each page. At the heart of Logseq is the [[lsg/Block]]: a Markdown list item that can contain any Markdown and can have child blocks. A page can have several top-level blocks, each with children, grandchildren and so on.
		- What I love most is how [[lsg/Logseq-Markdown]] reads as plain text. Markdown looks like tidy, readable web content in a browser, and unlike raw HTML, it reads just as well as a text file. In Logseq's Markdown, a thought I nest under another is indented under it in the file, so I see at a glance which thought belongs to which, in Neovim as much as in Logseq. Here is [[Foods/Fruits/Apple]] as text. Each variety is nested under "Varieties I've tried", and each note about a variety is nested under that variety:
			- ```text
			  tags:: [[lsg/Example]]

			  - This page is an example for [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], showing blocks nested under blocks.
			  - Varieties I've tried
			  	- Honeycrisp
			  		- Sweet and crisp, for eating raw
			  	- Granny Smith
			  		- Tart, for baking
			  - Goes well with [[Foods/Fruits/Banana]] in a smoothie
			  ```
	- ## Why You'd Care
		- Your garden is a folder of Markdown files that read well wherever you open them: as text in your editor, in Logseq's app, or as a website that `lsg publish` makes from it. You can search them with `grep`, track them with Git, and read them without Logseq.
	- ## Why Neovim
		- Because Logseq saves plain text, you can read and change every page directly, with the Vim editing you already know. logseq-gardener adds what you'd miss from Logseq's app. [LazyVim's usual LSP keymaps](https://www.lazyvim.org/keymaps#lsp) work on links: `gd` opens the linked page, `K` previews it in a pop-up window, and `gr` lists the pages that link to it. When you type `[[`, the completion menu lists the names of the pages in your graph. A [[lsg/Language-Server]] makes all of this work: it reads every page of your graph, as a language server for a programming language reads the files of a program.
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
		- When lazy.nvim installed the plugin, it downloaded the whole logseq-gardener repository, lessons included, to `~/.local/share/nvim/lazy/logseq-gardener`. With a page of your graph open, open a lesson from there on the right and keep it there:
			- ```text
			  :vsplit ~/.local/share/nvim/lazy/logseq-gardener/logseq-gardener-docs/pages/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___05-Capture-and-Nest-a-Thought.md
			  :setlocal winfixbuf
			  ```
		- If Neovim says the file doesn't exist, run `:echo stdpath('data')` (Neovim) to see where Neovim keeps its data on your computer; lazy.nvim puts each plugin in the `lazy` folder inside it ([lazy.nvim's default `root`](https://github.com/folke/lazy.nvim/blob/main/lua/lazy/core/config.lua)).
		- `:vsplit` (Vim) opens the file in a new window on the right. `:setlocal winfixbuf` (Neovim) keeps that window on the lesson, so a command can't put another page in it by mistake. Press `Ctrl-w h` (Vim) to go back to your page, and `Ctrl-w l` to read the lesson. Each window keeps its own cursor, so you come back to the same place in both. The lessons in that folder match the release of the plugin you installed, so their keymaps match what your plugin does. When this site shows a newer lesson, `:Lazy update` (LazyVim, lazy.nvim) brings the plugin and its lessons up to the latest release.
		- Do the steps with the cursor in your page's window. I tried the lessons' keymaps from the lesson window: `\jj` failed there with `E1513`, because it would have replaced the lesson, and `gd`, `Ctrl-o` and `<Space><Space>` changed nothing. From your page's window, all of them work as the lessons describe. In the lesson window, `za` (Vim) opens a collapsed answer.
		- If you'd rather not split, read the lessons on this site in a browser window beside the terminal, and switch windows with your desktop's keys. Click a collapsed answer to open it. Lesson 01 has to be read that way, because it installs the plugin.
	- ## Start Here
		- If `lsg`'s plugin is already in your LazyVim, open a page in your graph, run `:Lsg status`, and press `<Space>snl` to read the whole answer. If it names your graph's folder, run the `:edit` command in the last step of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]]; it opens [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]] in Neovim.
		- Otherwise, start at the first lesson.
		- If you have no Logseq graph yet, or you'd rather keep the lessons' blocks out of yours, the first Write lesson, [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]], has an optional section that sets up a practice copy of this documentation graph.
	- ## The Lessons
		- Each lesson ends with a result you can see and a few questions to answer from memory. In [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] you add the plugin to your LazyVim and check that the plugin reads your graph. The rest of the book has two parts.
		- ### Navigate
			- In this part you move around the pages of this documentation graph, starting with the lesson pages themselves, and you save nothing. Each lesson ends with the cursor on the link to the next one.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]: peek at a page with `K`, follow links with `gd`, and come back with `Ctrl-o`.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]]: list the places that link to a page with `gr`, the places that name it without a link with `\u`, and the pages under a namespace with `\h`.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]: open a page by name with `\p` and `\P`, find a keymap with `<Space>sk`, jump to a heading with `<Space>ss`, and fold blocks with the `z` keys.
		- ### Write
			- In this part you write in your own graph, with the lesson open beside it, as the section Read the Lessons Beside Your Editor above describes.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]: open today's journal or any day's, write a thought, nest a second thought under it, move a thought with what's under it, and keep a long thought in one block.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-a-Page-Follow-It-and-Come-Back]]: complete a link to an existing page, link a page that does not exist yet, and follow it. Its steps work as written, and I'm rewriting it to match lessons 01 and 02.
			- 07 Tag and Reference Blocks, planned.
			- 08 Track Tasks, planned.
			- 09 Tend the Garden, planned.
		- [[lsg/LazyVim-Logseq-Book-Plan]] says what each lesson covers. [[lsg/Ref/Neovim-Cheat-Sheet]] is the page to keep open beside Neovim. [[lsg/Ref/Logseq-Desktop-in-Neovim]] lists what Logseq's app does and how to do each thing in Neovim.
	- ## How The Keymaps Are Grouped
		- A [[lsg/Keymap]] is a key or a short sequence of keys that runs an action, such as `gd` or `\jj`. Each keymap these lessons introduce comes from LazyVim or from logseq-gardener, and once you know which, you can guess what it does.
			- LazyVim's own keymaps work in a graph as they do in code: `gd` goes to a definition, `K` shows what is under the cursor, `gr` lists references and `<Space>cr` renames. A link's page is its definition.
			- logseq-gardener's keymaps start with `\`, LazyVim's [[lsg/Local-Leader]], which starts the keymaps of one kind of file. In a Logseq graph, `\` opens a menu named `logseq` that lists them: journals under `\j`, pages under `\p`, tasks under `\t`.
			- logseq-gardener also maps Enter, `Tab` and `Shift-Tab` in Insert mode to do what they do in Logseq: Enter starts the next [[lsg/Block]], `Tab` nests it and `Shift-Tab` lifts it out.
		- When a keymap slips your mind, press `\` and read the menu, or press `<Space>sk` and type part of what it does. Finding it again takes a few seconds, and it sticks better than one looked up in a list.
	- ## Where This Is Checked
		- We pressed each lesson's keymaps in LazyVim in a terminal, in a profile and graph made for the purpose, and compared the screen with the lesson. `mise run nvim:lazyvim-check` plays the first session's steps headless and fails when a step stops working.
	- ## Clean Up
		- The notes you write are in your graph, to keep or delete like any other. To take the plugin out of LazyVim, delete `lua/plugins/logseq-gardener.lua` and run `:Lazy clean`.
		- If you made the practice graph in lesson 05, delete it when you finish:
		  collapsed:: true
			- ```sh
			  rm -rf ~/lsg-practice
			  ```
	- ## About the Title
		- The working title borrows the idea, not the text, of [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) by Dusty Phillips, which helped me learn LazyVim by explaining each key carefully. This book is separate and unaffiliated, and the prose is original. [[lsg/LazyVim-Logseq-Book-Plan]] lists what the book borrows in method.
