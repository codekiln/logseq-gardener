tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/How To/Edit a Logseq Graph in Neovim]], [[lsg/Ref/Neovim Cheat Sheet]], [[lsg/Tutorial/Neovim/Follow Links Between Pages]]

- # LazyVim Logseq for Ambitious Developers
	- ## What This Is
		- A short book that helps you learn to keep a Logseq [[lsg/Graph]] in LazyVim with `lsg`. You work in the LazyVim you use every day and in your own graph, and you finish the first session in an afternoon.
		- If you have no Logseq graph yet, or you'd rather keep the lessons' notes out of yours, the first lesson ends with an optional section that sets up a practice copy of this documentation graph.
		- The working title borrows the idea, not the text, of [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) by Dusty Phillips, which helped me learn LazyVim by explaining each key carefully. This book is separate and unaffiliated, and the prose is original. [[lsg/LazyVim-Logseq-Book-Plan]] lists what the book borrows in method.
	- ## Read the Lessons Beside Your Editor
		- I read each lesson on this site in a browser window beside the terminal where LazyVim runs in tmux, so the step and the screen it describes are both in view:
			- ```text
			  ┌──────────────────────────────┐┌──────────────────────────────┐
			  │ Browser                      ││ Terminal: tmux               │
			  │                              ││                              │
			  │ 02 Capture and Nest a Thought││ LazyVim, in your graph       │
			  │                              ││                              │
			  │ ### 1. Open today's journal  ││   2026_12_17.md              │
			  │ Press \ and wait a moment... ││ 1   -                        │
			  │                              ││                              │
			  └──────────────────────────────┘└──────────────────────────────┘
			  ```
		- On a tiling desktop such as Omarchy, open the browser and the terminal side by side, and move between them with the desktop's keys for moving focus. Elsewhere, put the two windows side by side and click or `Alt-Tab` between them. Moving between windows changes nothing in either: LazyVim keeps its mode and cursor, and the browser keeps your place in the lesson. Click a collapsed answer in the browser to open it.
		- If you'd rather stay in one window, open the lesson's file from a clone of this repository in a LazyVim split, with `:vsplit` and the path under `logseq-gardener-docs/pages/`, and move between the splits with `Ctrl-w w` (Vim). In the split, `za` (Vim) opens a collapsed answer. The steps assume the side-by-side layout, and the "Where you are" part of each lesson describes only the terminal.
		- If `lsg`'s plugin is already in your LazyVim, open a page in your graph, run `:Lsg status`, and press `<Space>snl` to read the whole answer. If it names your graph's folder, start at [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Capture-and-Nest-a-Thought]].
		- Otherwise, start at the first lesson.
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
