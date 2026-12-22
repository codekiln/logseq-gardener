tags:: [[Diataxis/Tutorial]]
alias:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Capture-and-Nest-a-Thought]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Capture and Nest a Thought
	- ## What You'll Create
		- Today's [[lsg/Journal]] in your graph, with a thought written as a [[lsg/Block]], a second thought nested under it, and a long thought kept in one block, saved as a Markdown file.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]] is done, and it ended with a page of your [[lsg/Graph]] on the left and this lesson on the right.
		- Practice in a copy of this documentation graph
		  collapsed:: true
			- Choose this if you don't have a Logseq graph yet, or you'd rather type this lesson's journal blocks and lesson 06's new page somewhere other than your own notes. When you delete the copy, you delete everything you saved in it.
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
			- The docs graph's `journals/` folder holds the project's daily log, so today's journal in your copy may already have entries. The `rm` line deletes today's journal from your copy, so `\jj` in step 1 opens an empty one.
			- Run `nvim pages/lsg.md`, then `:Lsg status` (logseq-gardener). Its message is too narrow for the whole path, so press `<Space>snl` (LazyVim, Noice) to read the message again in full, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]]. The graph folder in that message ends in `lsg-practice/logseq-gardener-docs`. Then run `:vsplit ~/.local/share/nvim/lazy/logseq-gardener/logseq-gardener-docs/pages/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___05-Capture-and-Nest-a-Thought.md` (Vim) and `:setlocal winfixbuf` (Neovim), and press `Ctrl-w h` (Vim). In this lesson and the next, use `~/lsg-practice/logseq-gardener-docs` wherever a step says `~/path/to/your-graph`.
			- When you're done with the book, delete the copy:
				- ```sh
				  rm -rf ~/lsg-practice
				  ```
	- ## Learning Goals
		- You'll reach today's journal, or the day before or after, from anywhere in your garden, so a passing thought gets written down before it's gone.
		- You'll shape your thoughts into an outline as you type, nesting one idea under another and moving an idea along with everything under it.
		- You'll see that your garden is plain text: each day's journal is a Markdown file you can read in any editor.
	- ## Steps
		- ### Where you are
			- In Neovim, in your graph's folder, with a page of your graph in the left window and this lesson in the right one. Press `Ctrl-w h` (Vim) to move to the left window, in Normal mode: the bottom left of the screen shows `NORMAL`. If it shows `INSERT`, press `Esc`. The left window shows the page's outline, a bullet on each block:
				- ```text
				  1   - A block of the page
				  2   │ - A block nested under it
				  ```
			- If your screen shows something else, quit with `:qa` (Vim) and open the two windows again:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
				- In Neovim, run `:vsplit ~/.local/share/nvim/lazy/logseq-gardener/logseq-gardener-docs/pages/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___05-Capture-and-Nest-a-Thought.md` (Vim), then `:setlocal winfixbuf` (Neovim), then press `Ctrl-w h` (Vim).
		- ### 1. Open today's journal
			- Press `\jj` (logseq-gardener), for **j**ournal, **j**ust today. `\` is LazyVim's [[lsg/Local-Leader]], as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. The left window shows today's journal, and the tab bar shows its file name, today's date. If you haven't written in it yet, it shows one empty bullet:
				- ```text
				  1   -
				  ```
			- If you have, it shows your blocks.
			- `\jy` and `\jt` (logseq-gardener) open yesterday's and tomorrow's journal, for **j**ournal **y**esterday and **j**ournal **t**omorrow. Each of these keymaps runs a command you can also type: `\jj` runs `:Lsg journal today` (logseq-gardener), `\jy` runs `:Lsg journal yesterday` and `\jt` runs `:Lsg journal tomorrow`.
		- ### 2. Step to the next day and back
			- Press `]j` (logseq-gardener). The left window shows tomorrow's journal, with one empty bullet unless you've already written in it. Press `[j` (logseq-gardener), and it shows today's again. From any journal, `]j` opens the day after it and `[j` the day before it, as Logseq's `g n` and `g p` do ([Logseq's keyboard shortcuts](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs)). logseq-gardener uses `]` and `[` for next and previous, as LazyVim does: in LazyVim, `]b` and `[b` go to the next and previous buffer ([LazyVim's keymaps](https://www.lazyvim.org/keymaps#general)). The `j` is for **j**ournal.
			- A day you haven't written in has no file yet. `:wall` saves a file for that day only after you type in it, so stepping through the days leaves no empty journals in your graph's `journals/` folder.
		- ### 3. Write a thought
			- If today's journal shows one empty bullet, press `A` (Vim). If it already has blocks, press `G` (Vim), then `o` (logseq-gardener) to start a new block below the last one. When that new bullet is indented under another block, press `Shift-Tab` (logseq-gardener) until it reaches the left edge.
			- You're in Insert mode now. Type `Capture a thought`. The line reads:
				- ```text
				  - Capture a thought
				  ```
			- logseq-gardener typed the space after the dash: when you type a character right after a lone `-`, the plugin puts a space before it. Each bullet is a block, and a page's file is a list of blocks.
		- ### 4. Start the next block and nest it
			- Still in Insert mode, press Enter (logseq-gardener). The next line starts with `- `, as Enter does in Logseq ([Logseq's keyboard shortcuts](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L205)). Press `Tab` (logseq-gardener), and the new block moves under `- Capture a thought`, one level in. Type `Nest this under it`:
				- ```text
				  - Capture a thought
				  │ - Nest this under it
				  ```
			- `Tab` nests a block under the block above it, together with the block's children. `Shift-Tab` lifts it back out. Try both, and end with `- Nest this under it` nested under `- Capture a thought`. In the file, each level of nesting is one tab, as [[lsg/Logseq-Markdown]] shows.
			- In a Logseq garden you nest a detail under the thought it belongs to, and the detail stays with that thought. `- Nest this under it` now folds away with `- Capture a thought`, as the recall answers folded in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]], and in step 5 it moves with `- Capture a thought`.
			- Both keys work in Insert mode, as in Logseq, where you press them while you edit a block ([Logseq's keyboard shortcuts](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L319-L323)). They also work in Normal mode, like Logseq's Tab on a block you selected with `Esc`. In Normal mode, `.` repeats the last `Tab` on the block under the cursor, the way it repeats any change ([`:help .`](https://vimhelp.org/repeat.txt.html#.)). I nest a run of blocks with `Tab`, `j`, `.`, `j`, `.`.
		- ### 5. Move a thought with what's under it
			- Still in Insert mode on `- Nest this under it`, press Enter, then `Shift-Tab`, so the new block starts at the left edge. Type this long thought, all on one line:
				- ```text
				  Keep a long thought in one block, even when it runs past the right edge of the window
				  ```
			- Press `Esc` to go back to Normal mode, then `2k` (Vim) to put the cursor on `- Capture a thought`, two lines up. Press `Alt-j` (logseq-gardener): `- Capture a thought` moves below the long thought, and `- Nest this under it` moves with it. Press `Alt-k` (logseq-gardener), and both move back above the long thought. Remember `Alt-k` and `Alt-j` by Vim's `k` and `j`, which move up and down. LazyVim maps `Alt-k` and `Alt-j` to move a line ([LazyVim's keymaps](https://www.lazyvim.org/keymaps#general)). In a page of a graph, logseq-gardener makes them move a block with its children, as Logseq's `mod+shift+up` and `mod+shift+down` do ([Logseq's keyboard shortcuts](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L285-L289)). In Logseq, `mod` is `Ctrl`, or `Cmd` on a Mac.
			- With the cursor still on `- Capture a thought`, type `yaO` (logseq-gardener): **y**ank **a**round the **O**utline block. `aO` is a text object for the block under the cursor with its children, the way Vim's `ap` is one for a paragraph ([`:help text-objects`](https://vimhelp.org/motion.txt.html#text-objects)). `yaO` copies the thought and `- Nest this under it` together, as Logseq copies a selected block with its children ([Logseq's copy of selected blocks](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1001-L1014)). `iO`, **i**nside, takes the block without its children. Both work with every operator: `daO` deletes a thought and everything under it, and `vaO` selects it so you can see what `aO` takes. LazyVim's lowercase `ao` and `io` take a block of code ([LazyVim's mini.ai text objects](https://www.lazyvim.org/plugins/coding#miniai)), so the capital O is the outline's block.
			- Your journal now ends with:
				- ```text
				  - Capture a thought
				  │ - Nest this under it
				  - Keep a long thought in one block, even when it runs past the right edge of the window
				  ```
		- ### 6. Make a thought a heading
			- With the cursor still on `- Capture a thought`, press `\H` (logseq-gardener), for **H**eading. The `H` is a capital because [`\h`]([[lsg/Keymap/Backslash-h]]) lists the pages under a page, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]]. A menu titled `Heading` opens. It lists `H1` to `H6`, `Auto` and `None`, the heading choices Logseq shows when you right-click a block's bullet ([Logseq's block menu](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L170-L180)):
				- ```text
				  1. H1
				  2. H2
				  3. H3
				  4. H4
				  5. H5
				  6. H6
				  7. Auto: heading:: true, sized by the block's depth
				  8. None: no heading
				  ```
			- Type `H3` and press Enter. The block becomes a level 3 heading, and `- Nest this under it` stays nested under it:
				- ```text
				  - ### Capture a thought
				  │ - Nest this under it
				  ```
			- A heading block starts with `#` marks, one for each level, as a Markdown heading does, and Logseq shows its text in larger type.
			- To skip the menu, type the level before the keymap, the way a count goes before a Vim command ([`:help count`](https://vimhelp.org/intro.txt.html#count)). Press `2\H`, and the line reads `- ## Capture a thought`. `\H` runs `:Lsg heading` (logseq-gardener), so `:Lsg heading 2` does the same. To set the heading of several blocks at once, select their lines with `V` (Vim) and press `\H`.
			- After links, headings are what I write most in my own garden. I start each part of my day with a heading block and nest that part's blocks under it, so I can read the day section by section and close a section with [`za`]([[lsg/Keymap/za]]) (Vim), as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]].
			- This thought doesn't start a section, so take the heading off: press `\H` again, type `None` and press Enter. The line reads `- Capture a thought` again.
		- ### 7. Wrap a long thought
			- Press `G` to put the cursor on `- Keep a long thought in one block`, then press `gqq` (Vim). `gq` is Vim's operator for formatting lines, and `gqq` formats the line under the cursor ([`:help gq`](https://vimhelp.org/change.txt.html#gq)); I know no mnemonic for its `q`. In a page of a graph, logseq-gardener breaks the line so it fits in 80 columns, and the next line starts two spaces right of the bullet:
				- ```text
				  - Keep a long thought in one block, even when it runs past the right edge of
				    the window
				  ```
			- The text is still one block: a line that starts two spaces right of a bullet continues that block, as [[lsg/Logseq-Markdown]] shows. logseq-gardener never breaks a line inside a `[[link]]`, so a wrapped link still works.
			- In my own garden I leave most blocks on one line. LazyVim already wraps a long line on screen in a Markdown file ([LazyVim's autocmds](https://github.com/LazyVim/LazyVim/blob/main/lua/lazyvim/config/autocmds.lua)), and a block on one line keeps `git diff` to the words I changed.
		- ### 8. Save the journal
			- Type `:wall` (Vim) and press Enter to save all your changes at once ([`:help :wall`](https://vimhelp.org/editing.txt.html#%3Awall)). Vim calls saving "writing", so `:wall` is **w**rite **all**. At the bottom right of the screen, Neovim shows the message it prints after a save, with the file's full path:
				- ```text
				  "~/path/to/your-graph/journals/2026_12_17.md" [New] 4L, 132B
				  ```
			- The path starts with your graph's folder, and the file's name is today's date in your time zone. When today's journal already had blocks, the counts are larger and `[New]` doesn't appear.
			- That file is the whole journal. It's plain Markdown in your graph's `journals/` folder, so you can read it in any editor, search it with `grep` and keep it in Git, and Logseq shows the same blocks when it opens the graph.
			- Keep this journal open; in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]] you add blocks to it that link a project and a person.
	- ## What You've Learned
		- You can now get to any day's journal and write in it as an outline. `\jj` opens today's journal, and `[j` and `]j` step through the days. Enter starts the next block, `Tab` and `Shift-Tab` nest and lift it, `Alt-k` and `Alt-j` move it with its children, `yaO` and `daO` copy and delete it with its children, `\H` makes it a heading, `gqq` wraps it, and `:wall` saves.
		- Press `Ctrl-w l` (Vim) to move to this lesson's window. Answer from memory, then press `za` (Vim) on a question to check, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], and [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] shows how to write and review cards in your own graph. `za` changes this page, so run `:edit!` (Vim) when you've checked them.
			- Which keymap opens tomorrow's journal? #card
			  collapsed:: true
				- `\jt` (logseq-gardener), for **j**ournal **t**omorrow.
			- You're on a journal. Which keymap opens the day before it? #card
			  collapsed:: true
				- `[j` (logseq-gardener). `]j` opens the day after.
			- Which key nests a block under the one above it? #card
			  collapsed:: true
				- `Tab` (logseq-gardener), while you type in the block or in Normal mode.
			- How do you move a block up past the block above it, children and all? #card
			  collapsed:: true
				- `Alt-k` (logseq-gardener). `Alt-j` moves it down.
			- How do you delete a block together with the blocks nested under it? #card
			  collapsed:: true
				- `daO` (logseq-gardener), **d**elete **a**round the **O**utline block. `diO` deletes the block alone and moves its children up into its place.
			- How do you make the block under the cursor a level 2 heading without opening a menu? #card
			  collapsed:: true
				- `2\H` (logseq-gardener): the count picks the level. `\H` alone opens the `Heading` menu, where `None` takes the heading away.
		- Next you'll link a thought to a project you keep and to a person you work with, and start the person's page by naming it. In this lesson's window, run `:edit! %:h/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___06-Link-the-Things-You-Keep.md` to open [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]] in this window. You set `winfixbuf` on this window, so a plain `:edit` stops with `E1513: Cannot switch buffer. 'winfixbuf' is enabled`, and `:edit!` switches the page anyway ([`:help 'winfixbuf'`](https://neovim.io/doc/user/options.html#'winfixbuf')).
