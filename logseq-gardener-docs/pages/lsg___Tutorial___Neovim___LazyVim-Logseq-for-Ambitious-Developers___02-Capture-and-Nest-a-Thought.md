tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim Cheat Sheet]]

- # Tutorial: Capture and Nest a Thought
	- ## What You'll Create
		- Today's journal page, with a thought written as a bullet and a second thought nested under it.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] is done. Open the practice graph the same way:
			- ```sh
			  export NVIM_APPNAME=lsg-lazyvim
			  cd ~/lsg-practice/logseq-gardener-docs
			  nvim pages/lsg.md
			  ```
	- ## Learning Goals
		- You'll open today's journal with one key, and find the key again in a menu.
		- You'll write a block, start the next one and nest it.
	- ## Steps
		- ### 1. Open today's journal
			- Press `\` and wait a moment. A menu named `logseq` lists the plugin's keys, such as `j` for journal and `p` for page. Pressing `j` shows the journal keys. Press `Esc` to close it.
			- `\` is LazyVim's local leader. I think of it as "the keys for this kind of file", and a Logseq graph is that kind of file here.
			- Now press `\jj`. The tab bar gets a second tab, named for today's date, and the page holds one empty bullet:
				- ```text
				  1   -
				  ```
			- The mnemonic is **j**ournal, **j**ust today. `\jt` and `\jy` open tomorrow's and yesterday's.
			- The page has no file yet. The file appears when you save, so a day you never write in leaves nothing behind.
		- ### 2. Write a thought
			- Press `A`, which appends at the end of the line. Type `Capture a thought`. The line reads:
				- ```text
				  1   - Capture a thought
				  ```
			- The space after the dash came from the plugin: the first character you type after a lone `-` follows a space. In Logseq, a note is a bullet, and a page's file is a list of them.
			- `A` is Vim's key, **A**ppend at the end of the line. I'd have liked a better mnemonic, but `A` is everywhere in Vim, so it pays back outside Logseq too.
		- ### 3. Start the next block and nest it
			- Press Enter. The next line starts with `- `, as Enter does in Logseq. Press `Tab`, and the new block moves under the first, with the one level of indent that Logseq uses. Type `Nest this under it`:
				- ```text
				  1   - Capture a thought
				  2   │ - Nest this under it
				  ```
			- `Tab` nests a block under the block above it, together with the block's children. `Shift-Tab` lifts it back out. Try both and end with the block nested.
			- Both keys work in insert mode, as in Logseq, where you press them while you edit a block.
		- ### 4. Write the file
			- Press `Esc`, then `:wall` and Enter, for "write all". The bottom line names the file:
				- ```text
				  "~/lsg-practice/logseq-gardener-docs/journals/2026_12_17.md" [New] 2L, 49B
				  ```
			- The file's name is today's date in your time zone, and the counts will differ.
	- ## What You've Learned
		- `\jj` opens today's journal. `A` starts typing at the end of a line, Enter makes the next block, and `Tab` and `Shift-Tab` nest and lift. `\` lists the rest.
		- Answer from memory: Which key opens tomorrow's journal? How do you find a key you forgot? The answers are `\jt`, and `\` or `<Space>sk`, which searches every key by what it does.
		- Next: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-Link-a-Page-Follow-It-and-Come-Back]].
