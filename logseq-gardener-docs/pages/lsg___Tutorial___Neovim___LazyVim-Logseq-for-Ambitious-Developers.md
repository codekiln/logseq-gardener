tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # LazyVim Logseq for Ambitious Developers
	- ## What is Logseq?
		- [[Logseq]] is a set of desktop and mobile applications for keeping a knowledge garden.
	- ## Why is Logseq awesome?
		- Logseq's conceptual model is fairly unique in the knowledge gardening world. Logseq is inspired by [Roam Research](https://roamresearch.com/), which pioneered the kind of knowledge garden that lets you nest thoughts as deeply as you like while also linking them together. Logseq translated that to Markdown. Using it has changed the way I write, think, and learn.
		- Before 1.0, the file-based Logseq was local-first and open source. Logseq had, and perhaps still has, a [plugin system](https://logseq.github.io/plugins/) that lets anyone change how Logseq renders and behaves by writing TypeScript.
		- See [[Logseq/Awesome]] for a longer description of what makes Logseq appealing.
	- ## Why make a new tool?
		- The performance of Logseq's desktop and mobile applications did not scale to the size of my knowledge gardens. I've created many Logseq graphs, and some of them are so large that opening one on the web on my phone took more than two minutes. Even on my relatively powerful computer, the desktop app sometimes lagged while I typed or completed a Logseq link.
		- [[Logseq/Original]] seemed to need to process the entire graph before it could take any action. The [[Logseq/App/Desktop]] is an Electron web application, and I thought that by focusing on a slimmer interface like Neovim, and using Rust to parse only the parts of the graph it needs at the moment and cache what it has already worked out, I could improve the performance while making it more fun for me to use.
	- ## Why `logseq-gardener`?
		- I live my life in Git, and few databases store their contents in a way that works well with a version control system like Git. I also live in the command line and in Neovim, so this project aims to let me keep using Logseq, keep publishing my graphs to the web (such as [my public knowledge garden](https://codekiln.github.io/logseq-encode-garden/)), and use Logseq's features from Neovim. I hope it's useful to others as well.
	- ## What is `logseq-gardener`?
		- logseq-gardener is a set of tools for working with a particular type of knowledge garden, which is a wiki of files that link to each other and convey information with those links.
			- Part of it is a command-line tool, `lsg`, for handling Logseq graphs.
			- Part of it is a static site generator which lets you view a Logseq graph on the web. If you visit this tutorial on the web at https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/, then you're viewing a static site produced by logseq-gardener.
			- Part of it is a Neovim plugin that works with LazyVim and which lets you keep a knowledge garden, notes you write, link and rearrange over years, in the format of Logseq before 1.0, the file-based 0.10 versions.
	- ## What is this user guide?
		- This short book, which happens to be written inside of a [[Logseq/Graph]], aims to help you learn knowledge gardening in Logseq's format, in LazyVim. I wrote it, with heavy AI assistance, for someone who knows Vim, and ideally Neovim or LazyVim, but may be new to Logseq or to keeping a garden. Each lesson takes one thing people do in a garden, such as writing today's journal or linking one page to another, and shows the keymaps that do it in LazyVim. You can finish the first session in an afternoon.
	- ## Why Neovim and LazyVim
		- The [[Logseq/App/Desktop]] of [[Logseq/Original]] is an [[IDE]] for writing [[Logseq-Flavored-Markdown]]. From a certain point of view, a [[Logseq/Graph]] is a codebase, and Vim is a great code editor. So the logseq-gardener Neovim plugin aims to make Neovim a suitable replacement for the features of the desktop app, and to make those features idiomatic for any LazyVim user.
		- A key feature for writing code in Neovim is the [[Language Server Protocol]], or _LSP_ for short. With the plugin, [LazyVim's usual LSP keymaps](https://www.lazyvim.org/keymaps#lsp) work on links: [`gd`]([[lsg/Keymap/gd]]) opens the linked page, [`K`]([[lsg/Keymap/Shift-k]]) (that's `Shift+k`) previews it in a small pop-up window, and [`gr`]([[lsg/Keymap/gr]]) lists the places in the graph that link to the page under the cursor. When you type `[[`, the completion menu lists the names of the pages in your graph. A [[lsg/Language-Server]] makes all of this work: it reads every page of your graph, just as a language server for a programming language reads the files of a program.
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
		- Do the steps with the cursor in your page's window. I tried the lessons' keymaps from the lesson window: the plugin's own, such as [`\jj`]([[lsg/Keymap/Backslash-jj]]) and `:Lsg page`, opened the page from my own graph in my page's window and moved the cursor there, leaving the lesson where it was. `:Lsg tutorial 06` in the lesson window moved that window on to the next lesson. LazyVim's [`gd`]([[lsg/Keymap/gd]]) and `<Space><Space>` and Vim's [`Ctrl-o`]([[lsg/Keymap/Ctrl-o]]) changed nothing there, because `winfixbuf` stops them, so I press `Ctrl-w h` first. From your page's window, all of them work as the lessons describe. In the lesson window, [`za`]([[lsg/Keymap/za]]) (Vim) opens a collapsed answer.
		- If you'd rather not split, read the lessons on this site in a browser window beside the terminal, and switch windows with your desktop's keys. Click a collapsed answer to open it. Lesson 01 has to be read that way, because it installs the plugin.
	- ## Start Here
		- If `lsg`'s plugin is already in your LazyVim, open a page in your graph, and run `:Lsg status`. If its window names your graph's folder, run `:Lsg tutorial 02` (logseq-gardener); it opens [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]] in Neovim.
		- Otherwise, start at the first lesson.
		- If you have no Logseq graph yet, or you'd rather keep the lessons' blocks out of yours, the first Write lesson, [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]], has an optional section that sets up a practice copy of this documentation graph.
	- ## The Lessons
		- Each lesson ends with a result you can see and a few questions to answer from memory. In [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] you add the plugin to your LazyVim and check that the plugin reads your graph. The rest of the book has two parts.
		- Each question to answer from memory is a flashcard, and this deck holds them all:
			- {{cards [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]}}
		- ### Navigate
			- In this part you move around the pages of this documentation graph, starting with the lesson pages themselves, and you save nothing. Each lesson ends with the cursor on the link to the next one.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]: peek at a page with [`K`]([[lsg/Keymap/Shift-k]]), follow links with [`gd`]([[lsg/Keymap/gd]]), and come back with [`Ctrl-o`]([[lsg/Keymap/Ctrl-o]]).
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]]: list the places that link to a page with [`gr`]([[lsg/Keymap/gr]]), the places that name it without a link with [`\u`]([[lsg/Keymap/Backslash-u]]), and the pages under a namespace with [`\h`]([[lsg/Keymap/Backslash-h]]).
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]: open a page by name with [`\p`]([[lsg/Keymap/Backslash-p]]) and [`\P`]([[lsg/Keymap/Backslash-Shift-p]]), find a keymap with [`<Space>sk`]([[lsg/Keymap/Space-sk]]), jump to a heading with [`<Space>ss`]([[lsg/Keymap/Space-ss]]), and fold blocks with the `z` keys.
		- ### Write
			- In this part you write in your own graph, with the lesson open beside it, as the section Read the Lessons Beside Your Editor above describes.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]: open today's journal or any day's, write a thought, nest a second thought under it, move a thought with what's under it, keep a long thought in one block, and write in the Journals view, with the days before today under it.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]]: link a project and a person from today's journal, pick a page's name a part at a time with `[[`, start a page by naming it, and step between links with [`]r`]([[lsg/Keymap/RightBracket-r]]) and [`[r`]([[lsg/Keymap/LeftBracket-r]]).
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]]: show a block from today's journal on other pages with [`\yr`]([[lsg/Keymap/Backslash-yr]]) and [`\ye`]([[lsg/Keymap/Backslash-ye]]), tag a page with `tags::`, and paste a screenshot into a block with [`\i`]([[lsg/Keymap/Backslash-i]]).
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]]: make a block a task and move it from started to done with [`\t`]([[lsg/Keymap/Backslash-t]]), check it off with [`\d`]([[lsg/Keymap/Backslash-d]]), give it a priority with [`\a`]([[lsg/Keymap/Backslash-a]]), [`\b`]([[lsg/Keymap/Backslash-b]]) and [`\c`]([[lsg/Keymap/Backslash-c]]), and list the tasks you haven't finished.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]]: write a flashcard with `#card` where the thing to remember came up, gather cards in a deck, and review the deck with [`\f`]([[lsg/Keymap/Backslash-f]]) when its cards are due.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/10-Tend-the-Garden]]: rename a page and every link to it with [`<Space>cr`]([[lsg/Keymap/Space-cr]]), merge two pages about the same thing, give a topic a page of its own, and check a rename from the command line with `lsg rename --dry-run`.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/11-See-and-Edit-a-Page-Live-in-a-Browser]]: see the page you're writing drawn as Logseq draws it in a browser with [`\V`]([[lsg/Keymap/Backslash-Shift-v]]), as you type, check off a task, change and nest blocks from the browser, and keep the browser on one page with [`<Space>uV`]([[lsg/Keymap/Space-u-Shift-v]]).
		- [[lsg/LazyVim-Logseq-Book-Plan]] says what each lesson covers. [[lsg/Ref/Neovim-Cheat-Sheet]] is the page to keep open beside Neovim. [[lsg/Ref/Logseq-Desktop-in-Neovim]] lists what Logseq's app does and how to do each thing in Neovim.
	- ## How The Keymaps Are Grouped
		- A [[lsg/Keymap]] is a key or a short sequence of keys that runs an action, such as [`gd`]([[lsg/Keymap/gd]]) or [`\jj`]([[lsg/Keymap/Backslash-jj]]). Each keymap these lessons introduce comes from LazyVim or from logseq-gardener, and once you know which, you can guess what it does.
			- LazyVim's own keymaps work in a graph as they do in code: [`gd`]([[lsg/Keymap/gd]]) goes to a definition, [`K`]([[lsg/Keymap/Shift-k]]) shows what is under the cursor, [`gr`]([[lsg/Keymap/gr]]) lists references and [`<Space>cr`]([[lsg/Keymap/Space-cr]]) renames. A link's page is its definition.
			- logseq-gardener's keymaps start with `\`, LazyVim's [[lsg/Local-Leader]], which starts the keymaps of one kind of file. In a Logseq graph, `\` opens a menu named `logseq` that lists them: journals under `\j`, pages under [`\p`]([[lsg/Keymap/Backslash-p]]), tasks under [`\t`]([[lsg/Keymap/Backslash-t]]).
			- logseq-gardener also maps Enter, [`Tab`]([[lsg/Keymap/Tab]]) and [`Shift-Tab`]([[lsg/Keymap/Shift-Tab]]) in Insert mode to do what they do in Logseq: Enter starts the next [[lsg/Block]], [`Tab`]([[lsg/Keymap/Tab]]) nests it and [`Shift-Tab`]([[lsg/Keymap/Shift-Tab]]) lifts it out.
		- When you forget a keymap, press `\` and read the menu, or press [`<Space>sk`]([[lsg/Keymap/Space-sk]]) and type part of what it does. Finding it again takes a few seconds, and you remember it better than one you looked up in a list.
	- ## Where This Is Checked
		- We pressed the lessons' keymaps in LazyVim in a terminal, in a profile and graph made for the purpose, and compared the screen with the lesson. `mise run nvim:first-session` rehearses the lessons and checks what LazyVim shows and what it saves.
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
