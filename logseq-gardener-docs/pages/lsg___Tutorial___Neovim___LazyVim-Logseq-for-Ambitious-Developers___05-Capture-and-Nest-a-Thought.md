tags:: [[Diataxis/Tutorial]]
alias:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Capture-and-Nest-a-Thought]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim Cheat Sheet]]

- # Tutorial: Capture and Nest a Thought
	- ## What You'll Create
		- Today's [[lsg/Journal]] in your graph, with a thought written as a [[lsg/Block]] and a second thought nested under it.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]] is done. Lessons 03 and 04 aren't written yet. This lesson starts the Write part, so it leaves the documentation graph for your own: quit Neovim with `:qa` and open a page of your graph:
			- ```sh
			  cd ~/path/to/your-graph
			  nvim pages/your-page.md
			  ```
		- Practice in a copy of this documentation graph
		  collapsed:: true
			- Choose this if you don't have a Logseq graph yet, or you'd rather type the next lessons' journal blocks and new page somewhere other than your own notes. When you delete the copy, everything you saved during the lessons goes with it.
			- This repository's `logseq-gardener-docs` folder is a Logseq graph. Clone a copy you can change freely:
				- ```sh
				  git clone --depth 1 https://github.com/codekiln/logseq-gardener ~/lsg-practice
				  cd ~/lsg-practice/logseq-gardener-docs
				  rm -f journals/$(date +%Y_%m_%d).md
				  ls
				  ```
			- You'll see the graph's folders:
				- ```text
				  assets  journals  logseq  pages
				  ```
			- The documentation keeps a project log in `journals/`, so today's journal may already have an entry. The `rm` line removes it from your copy, so the journal you open in the next lesson starts empty.
			- Run `nvim pages/lsg.md`, then `:Lsg status` as in step 4 of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]]. The path ends in `lsg-practice/logseq-gardener-docs`. In this lesson and the next, `cd ~/lsg-practice/logseq-gardener-docs` before you start `nvim`.
			- When you're done with the book, delete the copy:
				- ```sh
				  rm -rf ~/lsg-practice
				  ```
	- ## Learning Goals
		- You'll jump to today's journal from anywhere in your graph, so a passing thought gets written down before it's gone.
		- You'll find any keymap you've forgotten by describing what you want to do, so you never have to memorize a list.
		- You'll shape your thoughts into an outline as you type, nesting one idea under another the way Logseq does.
	- ## Steps
		- ### Where you are
			- In a terminal, in your graph's folder, with Neovim open on a page of your graph, in Normal mode: the bottom left of the screen shows `NORMAL`. If it shows `INSERT`, press `Esc` (Vim). The screen shows the page's outline, a bullet on each block, and the page's file name in the tab bar at the top:
				- ```text
				    your-page.md
				  1   - A block of the page
				  2   │ - A block nested under it
				  ```
			- If you read the lessons in a LazyVim split, this lesson is in the right window, and your cursor is in the left one. Press `Ctrl-w h` (Vim) if it isn't.
			- If your screen shows something else, quit with `:qa` (Vim) and open the page again:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
		- ### 1. Open today's journal
			- logseq-gardener's [[lsg/Keymap]]s start with `\`, LazyVim's [[lsg/Local-Leader]], and work only in a page of a Logseq graph. Many of LazyVim's own keymaps start with `<Space>` and work in every file.
			- Press `\` and wait a moment. A menu named `logseq` lists logseq-gardener's keymaps, such as `j` for journal and `p` for page. Pressing `j` shows the journal keymaps. Press `Esc` to close it. The menu comes from which-key (LazyVim, which-key.nvim), which shows the keys that can follow the ones you've pressed.
			- Now press `\jj` (logseq-gardener). The tab bar gets a second tab, named for today's date. If you haven't written in today's journal yet, the page shows one empty bullet:
				- ```text
				  1   -
				  ```
			- If you have, it shows your blocks.
			- The mnemonic is **j**ournal, **j**ust today. `\jt` and `\jy` (logseq-gardener) open tomorrow's and yesterday's.
			- A journal with nothing written has no file yet. The file appears when you save, so a day you never write in leaves nothing behind.
		- ### 2. Find a keymap you forgot
			- In Normal mode, press `<Space>sk` (LazyVim, snacks.nvim), for **s**earch **k**eymaps. A picker opens with every keymap defined in Neovim, and a box to type in. Type `Lsg`, and the list narrows to logseq-gardener's keymaps, because their actions run `:Lsg` commands. On my screen it looked like this, cut to fit:
				- ```text
				  ╭──────────────────── Keymaps ─────────────────────╮
				  │ Lsg                                       51/464 │
				  │──────────────────────────────────────────────────│
				  │ n \t      :Lsg task<CR>              Next task   │
				  │ n \a      :Lsg priority A<CR>        Priority A  │
				  │ n \ye     <Cmd>Lsg embed<CR>         Copy block  │
				  │ n ]j      <Cmd>Lsg journal next<CR>              │
				  │ n \jj     <Cmd>Lsg journal today<CR>             │
				  │ n \jt     <Cmd>Lsg journal tomorrow<CR>          │
				  │ n <Space>cl   callback               Lsp Info    │
				  │ n <Space>snl  callback               Noice Last  │
				  ╰──────────────────────────────────────────────────╯
				  ```
			- Each row shows the mode (`n` for Normal, `x` for Visual), the keys, what they run and a short description. The picker matches letters in order rather than whole words, so a few of LazyVim's keymaps, such as `Lsp Info`, slip in at the bottom. `Tab` and `Shift-Tab`, the outline keys you'll use in the next steps, run Lua functions instead of an `:Lsg` command, so typing `Lsg` leaves them out. Type `block` and you'll find them by their descriptions, `Indent block` and `Outdent block`.
			- Keep typing to narrow it to one task. `Lsg journal` leaves the journal keymaps: `\jj`, `\jt`, `\jy`, `[j` and `]j`. Press `Esc` to close the picker and go back to Normal mode.
			- I use `<Space>sk` more than any list of keymaps, because I usually remember what I want to do and not the keys.
		- ### 3. Write a thought
			- If today's journal shows one empty bullet, press `A` (Vim). If it already has blocks, press `G` (Vim), then `o` (Vim) to start a new block below the last one. When that new bullet is indented under another block, press `Shift-Tab` (logseq-gardener) until it reaches the left edge.
			- You're in Insert mode now. Type `Capture a thought`. The line reads:
				- ```text
				  - Capture a thought
				  ```
			- logseq-gardener typed the space after the dash: when you type a character right after a lone `-`, the plugin puts a space before it. Each bullet is a block, and a page's file is a list of blocks.
		- ### 4. Start the next block and nest it
			- Still in Insert mode, press Enter (logseq-gardener). The next line starts with `- `, as Enter does in Logseq. Press `Tab` (logseq-gardener), and the new block moves under `Capture a thought`, with the one level of indent that Logseq uses. Type `Nest this under it`:
				- ```text
				  - Capture a thought
				  │ - Nest this under it
				  ```
			- `Tab` nests a block under the block above it, together with the block's children. `Shift-Tab` lifts it back out. Try both and end with the block nested. Keep these two blocks; lesson 03 adds links to them.
			- Both keys work in Insert mode, as in Logseq, where you press them while you edit a block. They also work in Normal mode, like Logseq's Tab on a block you selected with `Esc`. Press `Esc`, then `Shift-Tab` and `Tab`, and the block comes out and goes back in with your cursor still on its text.
			- In Normal mode, `.` (Vim) repeats the last `Tab` on the block under the cursor, the way it repeats any change. I nest a run of blocks with `Tab`, `j`, `.`, `j`, `.`.
		- ### 5. Save the journal
			- Press `Esc` to go back to Normal mode, then type `:wall` (Vim) and press Enter to save all your changes at once. Vim calls saving "writing", so `:wall` is **w**rite **all**. The bottom line names the file:
				- ```text
				  "journals/2026_12_17.md" [New] 2L, 49B
				  ```
			- The file's name is today's date in your time zone, and the counts will differ. `[New]` appears only when today's journal had no file before.
	- ## What You've Learned
		- `\jj` opens today's journal, `<Space>sk` finds a keymap by what it does, Enter makes the next block, and `Tab` and `Shift-Tab` nest and lift.
		- Answer from memory, then open the answer to check:
			- Which keymap opens tomorrow's journal?
				- Answer
				  collapsed:: true
					- `\jt` (logseq-gardener), for **j**ournal **t**omorrow.
			- How do you find a keymap you forgot?
				- Answer
				  collapsed:: true
					- `<Space>sk` (LazyVim, snacks.nvim), then type part of what it does, such as `Lsg journal`. Or press `\` and read the `logseq` menu.
			- Which key nests a block under the one above it?
				- Answer
				  collapsed:: true
					- `Tab` (logseq-gardener), while you type in the block or in Normal mode.
		- Next: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-a-Page-Follow-It-and-Come-Back]].
