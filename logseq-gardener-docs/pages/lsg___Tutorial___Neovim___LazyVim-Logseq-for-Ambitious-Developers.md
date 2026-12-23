tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # LazyVim Logseq for Ambitious Developers
	- ## What is Logseq?
		- The original [Logseq](https://logseq.com/) was a Desktop and phone application for manipulating a knowledge garden of Logseq-Flavored Markdown files in a particular folder combination. I loved it, and used it since it was in its infancy. Similar to https://obsidian.md/, before version 1.0, Logseq used text files on your computer. As of 1.0, Logseq now uses a database version; they no longer are oriented at the flat-file model. That's what prompted me to start this project. 
	- ## Why is Logseq awesome?
		- For me, the single most unique part of Logseq is its conceptual model. Logseq is inspired by https://roamresearch.com/, which pioneered the type of knowledge garden that allows one to infinitely indent thoughts. This has changed the way I write and think.
		- The other compelling thing about Logseq for me was that it was implemented in a local-first and open-source way. It had a great plugin system; people could extend the rendering and behavior of the system by using typescript. There's a lot I could say about it.
	- ## Why make a new tool?
		- The performance of Logseq's desktop and mobile applications didn't scale to the size of the knowledge gardens I had. I've created many logseq graphs, and some of them are so large that opening them in the web on a phone took 2+ minutes. Sometimes, the desktop app on my relatively powerful computer required an unacceptable latency for typing or completing Logseq links.
			I thought that the computational model wasn't one that I needed. In their model, the entire graph needed to be processed by the system before any action could be taken. The original application was an Electron web application, and I thought that by focusing on a slimmer UI surface like Neovim, and using rust to only parse important parts of the graph at a time, caching intermediate representations, I could improve the performance while making it more fun to use for me.
	- ## Why `logseq-gardener`?
		- I live my life in git, and very few databases store their contents in a way that's amenable to a source version control system like git. I also live my life in the command line and in Neovim, so this project aims to make it possible for me to continue using Logseq, publishing my various graphs to the web (such as https://codekiln.github.io/logseq-encode-garden/), and continue using Logseq-centric features from Neovim. I hope it's relevant to others as well.
	- ## What is `logseq-gardener`?
		- logseq-gardener is a set of tools for working with a particular type of knowledge garden, which is a wiki of files that link to each other and convey information with those links. 
			- Part of it is a command-line tool, `lsg`, for handling Logseq graphs. 
			- Part of it is a static site generator which lets you view a Logseq graph on the web. If you visit this tutorial on the web at https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/, then you're viewing a static site produced by logseq-gardener.
			- Part of it is a Neovim plugin that works with LazyVim and which lets you keep a knowledge garden, notes you write, link and rearrange over years, in the format of Logseq before 1.0, the file-based 0.10 versions.
	- ## What is this document?
		- This short book helps you learn knowledge gardening in Logseq's format, in LazyVim. I wrote it for someone who knows Vim, and ideally Neovim or LazyVim, but may be new to Logseq or to keeping a garden. Each lesson takes one thing people do in a garden, such as writing today's journal or linking one page to another, and shows the keymaps that do it in LazyVim. You finish the first session in an afternoon.
	- ## Taxonomies for Knowledge
		- I like Logseq because it's opinionated and still flexible. It's a flavor of markdown that has two separate levels of hierarchies. Hierarchies are good for organizing taxonomies of knowledge. 
		- The highest level of hierarchy is _in the page names_. Each logseq page is part of a [[Namespace]]. A slash separates namespace components. If you use Logseq to create pages at [[Foods/Fruits/Apple]] and [[Foods/Fruits/Banana]], then on the filesystem, those pages will be at `./pages/Foods___Fruits___{Apple,Banana}.md`, so when you list the folder, they sort next to each other, with the parent page [[Foods/Fruits]] right above them and a sibling such as [[Foods/Fruits/Cherry]] beside them. This graph has those pages, so you can open each one:
			- ```text
			  pages/
			    Foods___Fruits.md
			    Foods___Fruits___Apple.md
			    Foods___Fruits___Banana.md
			    Foods___Fruits___Cherry.md
			  ```
		- The second level of hierarchy is _inside of each page's bullets_. At the heart of Logseq is the [[lsg/Block]]: a Markdown list item that can contain any Markdown and can have child blocks. A page can have several top-level blocks, each with children, grandchildren and so on.
		- Markdown was originally created to solve a problem: how can we make a text file syntax that is very understandable and readable in a file viewer, and yet have it represent the accessible content of a webpage's HTML?  Markdown was designed to make HTML documents more beautiful to read from a command line. 
		- Like markdown, [[lsg/Logseq-Markdown]] is easy to read as plain text. But Logseq Flavored Markdown enables one to or even encourages one to "nest" thoughts. In Logseq's Markdown, a thought I nest under another is indented under it in the file, so one can see at a glance the contextual proximity of each thought, in Neovim as much as in Logseq. Here is [[Foods/Fruits/Apple]] as text. Each variety is nested under "Varieties I've tried", and each note about a variety is nested under that variety:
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
	- ## Files are ownership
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
		- The plugin came with this book. With a page of your graph open, open a lesson on the right, such as lesson 05, and keep it there:
			- ```text
			  :vertical Lsg tutorial 05
			  :setlocal winfixbuf
			  ```
		- `:Lsg tutorial` (logseq-gardener) opens the book from a copy in Neovim's data folder; with a lesson's number, such as `05`, it opens that lesson, and `:vertical` (Vim) puts it in a new window on the right. The name echoes Neovim's own tutorial, `:Tutor` (Neovim). `:setlocal winfixbuf` (Neovim) keeps that window on the lesson, so a command can't put another page in it by mistake. Press `Ctrl-w h` (Vim) to go back to your page, and `Ctrl-w l` to read the lesson. Each window keeps its own cursor, so you come back to the same place in both. The lessons match the release of the plugin you installed, so their keymaps match what your plugin does. When this site shows a newer lesson, `:Lazy update` (LazyVim, lazy.nvim) brings the plugin up to the latest release, and the next `:Lsg tutorial` brings the lessons with it. Folds you close and notes you add in the book stay, except on lines the new release also changed.
		- Do the steps with the cursor in your page's window. I tried the lessons' keymaps from the lesson window: `\jj` failed there with `E1513`, because it would have replaced the lesson, and `gd`, `Ctrl-o` and `<Space><Space>` changed nothing. From your page's window, all of them work as the lessons describe. In the lesson window, `za` (Vim) opens a collapsed answer.
		- If you'd rather not split, read the lessons on this site in a browser window beside the terminal, and switch windows with your desktop's keys. Click a collapsed answer to open it. Lesson 01 has to be read that way, because it installs the plugin.
	- ## Start Here
		- If `lsg`'s plugin is already in your LazyVim, open a page in your graph, run `:Lsg status`, and press `<Space>snl` to read the whole answer. If it names your graph's folder, run `:Lsg tutorial 02` (logseq-gardener); it opens [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]] in Neovim.
		- Otherwise, start at the first lesson.
		- If you have no Logseq graph yet, or you'd rather keep the lessons' blocks out of yours, the first Write lesson, [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]], has an optional section that sets up a practice copy of this documentation graph.
	- ## The Lessons
		- Each lesson ends with a result you can see and a few questions to answer from memory. In [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] you add the plugin to your LazyVim and check that the plugin reads your graph. The rest of the book has two parts.
		- Each question to answer from memory is a flashcard, and this deck holds them all:
			- {{cards [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]}}
		- ### Navigate
			- In this part you move around the pages of this documentation graph, starting with the lesson pages themselves, and you save nothing. Each lesson ends with the cursor on the link to the next one.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]: peek at a page with `K`, follow links with `gd`, and come back with `Ctrl-o`.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]]: list the places that link to a page with `gr`, the places that name it without a link with `\u`, and the pages under a namespace with `\h`.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]: open a page by name with `\p` and `\P`, find a keymap with `<Space>sk`, jump to a heading with `<Space>ss`, and fold blocks with the `z` keys.
		- ### Write
			- In this part you write in your own graph, with the lesson open beside it, as the section Read the Lessons Beside Your Editor above describes.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]: open today's journal or any day's, write a thought, nest a second thought under it, move a thought with what's under it, and keep a long thought in one block.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]]: link a project and a person from today's journal, pick a page's name a part at a time with `[[`, start a page by naming it, and step between links with `]r` and `[r`.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]]: show a block from today's journal on other pages with `\yr` and `\ye`, tag a page with `tags::`, and paste a screenshot into a block with `\i`.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]]: make a block a task and move it from started to done with `\t`, check it off with `\d`, give it a priority with `\a`, `\b` and `\c`, and list the tasks you haven't finished.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]]: write a flashcard with `#card` where the thing to remember came up, gather cards in a deck, and review the deck with `\f` when its cards are due.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/10-Tend-the-Garden]]: rename a page and every link to it with `<Space>cr`, merge two pages about the same thing, give a topic a page of its own, and check a rename from the command line with `lsg rename --dry-run`.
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
		- `:Lsg tutorial` keeps its copy of the book in the `lsg` folder of Neovim's data folder, which `:echo stdpath('data') .. '/lsg'` (Neovim) shows. Delete that folder to take the copy out; the next `:Lsg tutorial` makes a fresh one.
		- If you made the practice graph in lesson 05, delete it when you finish:
		  collapsed:: true
			- ```sh
			  rm -rf ~/lsg-practice
			  ```
	- ## About the Title
		- The working title borrows the idea, not the text, of [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) by Dusty Phillips, which helped me learn LazyVim by explaining each key carefully. This book is separate and unaffiliated, and the prose is original. [[lsg/LazyVim-Logseq-Book-Plan]] lists what the book borrows in method.
