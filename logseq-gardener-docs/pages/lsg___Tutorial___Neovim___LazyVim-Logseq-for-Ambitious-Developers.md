tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/How To/Edit a Logseq Graph in Neovim]], [[lsg/Ref/Neovim Cheat Sheet]], [[lsg/Tutorial/Neovim/Follow Links Between Pages]]

- # LazyVim Logseq for Ambitious Developers
	- ## What This Is
		- A short book that helps you learn to keep a Logseq graph in LazyVim with `lsg`. You finish the first session in an afternoon, in a scratch copy of LazyVim and a practice copy of this documentation graph, so nothing of yours changes.
		- The working title borrows the idea, not the text, of [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) by Dusty Phillips, which helped me learn LazyVim by explaining each key carefully. This book is separate and unaffiliated, and the prose is original. [[lsg/LazyVim-Logseq-Book-Plan]] lists what the book borrows in method.
	- ## The First Session
		- Read these in order. Each ends with a result you can see and a few questions to answer from memory.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]]: a LazyVim that reads its own folders, the plugin installed, a practice graph open, and the server attached.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Capture-and-Nest-a-Thought]]: open today's journal, write a thought, and nest a second thought under it.
			- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-Link-a-Page-Follow-It-and-Come-Back]]: complete a link to an existing page, link a page that does not exist yet, read it, follow it, list what links to it, write the files and check them.
		- After that, [[lsg/Tutorial/Neovim/Follow Links Between Pages]] goes further through the documentation graph, and [[lsg/Ref/Neovim Cheat Sheet]] is the page to keep open beside Neovim.
	- ## How The Keys Are Grouped
		- You will meet fewer keys than the lessons use, because they sit in three places, and knowing the place tells you what a key does.
			- LazyVim's own keys work in a graph as they do in code. `gd` goes to a definition, `K` reads the thing under the cursor, `gr` lists references, `<Space>cr` renames. A link's page is its definition.
			- `\` is LazyVim's local leader, the key Vim keeps for keys that belong to one kind of file. In a Logseq graph, `\` opens a menu named `logseq` that lists every key the plugin adds: journals under `\j`, pages under `\p`, tasks under `\t`.
			- Logseq's outline keys are the ones Logseq uses: Enter for the next block, `Tab` to nest and `Shift-Tab` to lift out.
		- When a key slips your mind, press `\` and read the menu, or press `<Space>sk` and type part of what it does. Rediscovering a key costs a few seconds and teaches it better than looking it up in a list.
	- ## Where This Is Checked
		- Each lesson's keys and on-screen results were run in LazyVim in a terminal, in a profile and graph made for the run. The first session also runs as a headless check in `mise run nvim:lazyvim-check`, which fails when a lesson's step stops working.
	- ## Clean Up
		- When you finish, delete the scratch profile and the practice graph:
			- ```sh
			  rm -rf ~/.config/lsg-lazyvim ~/.local/share/lsg-lazyvim ~/.local/state/lsg-lazyvim ~/.cache/lsg-lazyvim ~/lsg-practice
			  ```
