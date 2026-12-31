tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]], [[lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages]]

- # Tutorial: Tend the Garden
	- ## Introduction
		- A knowledge garden is never finished: as you learn more, a name stops fitting, or one page ends up holding two topics.
		- You'll give the person's page from [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]] a new name, with every link to it changed ([Logseq 0.10.15's code for renaming a page](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L618-L643)); merge a second page about the same person into it ([Logseq 0.10.15's code for merging pages](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L568-L616)); and move the flashcards from [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] out of today's [[lsg/Journal]] onto a page of their own, with a link left where they were.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] is done, and it ended with today's journal in the left window and this lesson in the right one.
	- ## Learning Goals
		- You'll change a page's name when the name stops fitting, and every link to the page follows, so nothing in your garden points at the old name.
		- You'll merge two pages about the same thing into one when you find you've been writing in both.
		- You'll give a topic a page of its own when it outgrows the page it started on, and leave a link where it was.
	- ## Steps
		- ### Where you are
			- In Neovim, in your graph's folder, with today's journal in the left window and this lesson in the right one. Press `Ctrl-w h` (Vim) to move to the left window, in Normal mode: the bottom left of the screen shows `NORMAL`. If it shows `INSERT`, press `Esc`. The journal ends with the cards and the deck you wrote in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]], and the summary of your review under the deck. Under each card, logseq-gardener wrote six `card-` lines, left out here. If you deleted the cards, write one block `Keymaps to remember in [[LazyVim]]` with a `#card` block under it, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] step 1, so step 3 has a topic to move:
				- ```text
				  - Keymaps to remember in [[LazyVim]]
				  │ - Which keymap marks a task done in one press? #card
				  │ │ - `\d`, for **d**one
				  │ - `\t` makes a block a {{cloze task}} #card
				  - {{cards [[LazyVim]]}}
				  │ - Summary: 2 items, 2 review counts [[2026-12-22]]
				  │ │ - Remembered:   1 (50%)
				  │ │ - Forgotten :   1 (50%)
				  ```
			- If your screen shows something else, quit with `:qa` (Vim) and open the two windows again:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
				- In Neovim, run `:vertical Lsg tutorial 10` (logseq-gardener), then `:setlocal winfixbuf` (Neovim), then press `Ctrl-w h` (Vim) and [`\jj`]([[lsg/Keymap/Backslash-jj]]) (logseq-gardener) to open today's journal.
		- ### 1. Rename a page
			- You choose a page's name on the day you first link it, and sometimes a better name turns up later. Rename the person's page you started in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]]: give it the person's full name, or fix a spelling. If the name is right as it is, add something to it anyway, such as a surname, and rename it back at the end of the lesson. In the practice graph, Sam has told you their full surname, so `Person/Sam-Rivera` becomes `Person/Sam-Rivera-Diaz`.
			- Press `gg` (Vim) to go to the top of the journal, type `/Person\/` and press Enter (Vim). The cursor goes to the first link to a page under `Person/`, in the block you wrote in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]]. If your journal links another person first, press `n` (Vim) until the cursor reaches the person whose page you made. If today's journal has no link to the person, press `G`, `o`, and type `Talk to [[Person/` and their name, then `Esc`:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				                                          ^
				  ```
			- Press [`<Space>cr`]([[lsg/Keymap/Space-cr]]) (LazyVim), for **c**ode **r**ename ([LazyVim's keymaps](https://www.lazyvim.org/keymaps#lsp)). In code, it renames a variable everywhere the code uses it; in a garden, it renames the page under the cursor. A box titled `New Name` opens in the middle of the screen, with the page's name in it and the cursor after the name, in Insert mode. Type the change, `-Diaz` in the practice graph, and press Enter.
			- The link now reads `[[Person/Sam-Rivera-Diaz]]`. logseq-gardener changed every link to the page in your graph, along with tags, embeds and property values that name it, and renamed the page's file to `pages/Person___Sam-Rivera-Diaz.md`, the way Logseq renames a page ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L618-L643)). It made the changes in Neovim without saving them: in the tab bar, a dot after the journal's file name, such as `2026_12_22.md`, marks changes that aren't saved yet. Run `:wall` (Vim) to save every changed page, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]].
			- `<Space>cr` works on any link to the page, on a tag such as `#project`, and anywhere in the page itself, which renames that page. A rename takes the pages under the name along, as Logseq's does: renaming `Person` to `People` would rename `Person/Sam-Rivera-Diaz` to `People/Sam-Rivera-Diaz`. The cursor is still inside the person's link; you'll use the new name in step 2.
		- ### 2. Merge two pages about one thing
			- On a busy day I link a person by their first name, such as `[[Sam]]`, and a week later the first-name page holds blocks that belong on the person's page. Make such a page now, and then merge it into the person's page.
			- Press `G` (Vim) to go to the last line, and [`o`]([[lsg/Keymap/o]]) (logseq-gardener) to start a new block below it. When the new bullet is indented, press [`Shift-Tab`]([[lsg/Keymap/Shift-Tab]]) (logseq-gardener) until it reaches the left edge. Type `Coffee with [[` and the person's first name, such as `Coffee with [[Sam`. mini.pairs types the closing `]]`, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]], and the completion menu lists pages whose names contain those letters. Press `Esc` to close the menu and go back to Normal mode. The cursor is on the last letter of the name.
			- Press [`K`]([[lsg/Keymap/Shift-k]]), as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. The window shows `This page has no file.` and `1 reference`: the page has no file yet, and only the link you just typed names it. If the window shows a page with blocks, your graph already uses the name for something else; press `Esc`, type `cir` to change the name inside the brackets, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]], and try another, such as the first name and the first letter of the surname.
			- Press `Esc` to close the window, then [`gd`]([[lsg/Keymap/gd]]) to open the new page. Press `A` (Vim) after its empty bullet and type `Prefers meetings in the morning`. Press `Esc`, and run `:wall` to save the new page to its file, `pages/Sam.md`. The merge moves the blocks it finds in that file, so save before you merge. Press [`Ctrl-o`]([[lsg/Keymap/Ctrl-o]]) to come back to the journal, with the cursor inside `[[Sam]]`.
			- Press `<Space>cr`. In the `New Name` box, press `Ctrl-u` (Vim) to delete the name, type the person's page name as step 1 left it, `Person/Sam-Rivera-Diaz` in the practice graph, and press Enter.
			- Another page already has that name, so logseq-gardener merges the two, as Logseq does when you rename a page to a name in use ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L568-L616)). The block `Prefers meetings in the morning` moved to the end of the person's page, the file `pages/Sam.md` is gone, and the line in the journal reads `- Coffee with [[Person/Sam-Rivera-Diaz]]`. Run `:wall` to save the journal and the person's page.
			- Press `K` to see the result. The reference count is one higher than before the merge, such as `2 references`, and below a dividing line are the blocks of the person's page, which end with `- Prefers meetings in the morning`. Press `Esc` to close the window.
		- ### 3. Give a topic a page of its own
			- The cards from [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] are a topic that grows: each day I learn a keymap, I add a card. A journal is the place for the day, so I move a topic that keeps growing to a page of its own, and leave a link in the journal where it started. That's how I split a page.
			- Type `/^- Keymaps to` and press Enter. The cursor goes to the line `- Keymaps to remember in [[LazyVim]]`.
			- To move a block with the blocks under it to another page, press [`\m`]([[lsg/Keymap/Backslash-m]]) (logseq-gardener), for **m**ove. The command line opens in a box in the middle of the screen with `Lsg move ` already typed. Type `LazyVim/Keymaps`. The `LazyVim/` in front puts the new page in the `LazyVim` [[lsg/Namespace]], as `Person/` did in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]]. If the completion menu lists `LazyVim/Keymaps` as you type, your graph already uses that name, and the cards would go to the end of that page, so type another name, such as `LazyVim/Keymaps-to-Remember`, and use it in place of `LazyVim/Keymaps` below. Press Enter.
			- The block and both cards leave the journal, and a message at the top right says `Workspace edit Move the block to LazyVim/Keymaps`. The cursor is on `- {{cards [[LazyVim]]}}`. logseq-gardener put the block, with its children and their `card-` lines, at the end of the new page, `pages/LazyVim___Keymaps.md`, as Logseq does when you drag a block's bullet onto another page ([`dnd.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)). Logseq puts the block where you drop it; `\m` always puts it at the end of the page.
			- Press `O` (Vim) to start a new block above the cursor, and type `Keymaps to remember are on [[LazyVim/Keymaps`. Press `Esc` to close the menu and go back to Normal mode:
				- ```text
				  - Keymaps to remember are on [[LazyVim/Keymaps]]
				  - {{cards [[LazyVim]]}}
				  │ - Summary: 2 items, 2 review counts [[2026-12-22]]
				  │ │ - Remembered:   1 (50%)
				  │ │ - Forgotten :   1 (50%)
				  ```
			- The move changed both pages without saving them, as the rename in step 1 did. Run `:wall` to save the journal and the new page. Then put the cursor inside `[[LazyVim/Keymaps]]` and press `K`: the window shows `- Keymaps to remember in [[LazyVim]]` with both cards under it. Press `Esc` to close the window.
			- The cards still belong to the deck: they sit under a block that links `[[LazyVim]]`, wherever that block is. Type `:Lsg cards [[LazyVim]]` and press Enter, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]]. The window shows `The deck holds 2 cards.`, and the cards come due on the days their `card-` lines say, because the lines moved with them. If a card has come due since lesson 09, such as the card you marked Forgotten, which comes due at midnight, the window shows that card instead, with `LazyVim/Keymaps ›` at the start of its top line: the page the card is on now. Press `q` to close the window.
		- ### 4. Rename from the command line
			- `lsg rename` does what `<Space>cr` does, from a shell. I use it to rename a page I have no link to in front of me, such as a namespace. Press [`Ctrl-/`]([[lsg/Keymap/Ctrl-Slash]]) (LazyVim, snacks.nvim) to open a terminal in your graph's folder ([LazyVim's keymaps](https://www.lazyvim.org/keymaps#general)). I have no mnemonic for `Ctrl-/`; it's the key LazyVim gives its terminal.
			- Type `lsg rename --dry-run`, the person's page name as it is now, and the name it had before step 1, and press Enter. In the practice graph:
				- ```sh
				  lsg rename --dry-run Person/Sam-Rivera-Diaz Person/Sam-Rivera
				  ```
			- `--dry-run` lists the files the rename would change and writes nothing. Your path and file names differ from these:
				- ```text
				  Renaming "Person/Sam-Rivera-Diaz" to "Person/Sam-Rivera" would change 2 files in /home/you/path/to/your-graph: 1 renamed, 0 deleted. Nothing was written.
				  journals/2026_12_22.md
				  pages/Person___Sam-Rivera-Diaz.md -> pages/Person___Sam-Rivera.md
				  ```
			- Without `--dry-run`, `lsg rename` changes the files on disk, and when the new name belongs to another page, merges the two as `<Space>cr` does. While Neovim has the graph open, I rename with `<Space>cr`, which changes the open pages too; I run `lsg rename` without `--dry-run` when Neovim isn't open on the graph. `lsg rename help` lists what else it changes, such as the favorites in `logseq/config.edn`.
			- Press `Ctrl-/` again to hide the terminal and go back to the journal.
		- ### 5. Keep the changes
			- `:wall` saved each change, so the new name, the merged page and the cards' new page are on disk. Keep them. If you added something to the person's name only for practice, rename it back now: put the cursor inside the person's link, press `<Space>cr`, press `Ctrl-u`, type the old name, press Enter, and run `:wall`. In the practice graph, everything goes when you delete the copy, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] says.
	- ## What You've Learned
		- You can now tend a garden as it grows. [`<Space>cr`]([[lsg/Keymap/Space-cr]]) renames the page under the cursor, its file and every link to it, and `:wall` saves the pages it changed. Renaming a page to a name another page has merges the two: the blocks go to the end of the other page, and the renamed page's file goes away. To give a topic its own page, move it there with [`\m`]([[lsg/Keymap/Backslash-m]]) and the page's name, and link the new page where it was. `lsg rename --dry-run` shows what a rename would change from a terminal, which `Ctrl-/` opens in your graph's folder.
		- Press `Ctrl-w l` (Vim) to move to this lesson's window. Answer from memory, then press `za` (Vim) on a question to check, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]. `za` changes this page, so run `:edit!` (Vim) when you've checked them.
			- How do you rename a page and every link to it? #card
			  collapsed:: true
				- Put the cursor on a link to the page, or on the page, and press `<Space>cr` (LazyVim), for **c**ode **r**ename. Then run `:wall` to save the pages it changed.
			- How do you merge two pages about the same thing? #card
			  collapsed:: true
				- Save both, then rename one of them to the other's name with `<Space>cr`. Its blocks go to the end of the other page, and its file goes away.
			- How do you move a block, with the blocks under it, to a new page and leave a link behind? #card
			  collapsed:: true
				- Press `\m` on the block, for **m**ove, type the new page's name and press Enter. Then link the new page where the block was, and run `:wall` to save both pages.
			- How do you see which files a rename would change, without changing them? #card
			  collapsed:: true
				- Run `lsg rename --dry-run OLD NEW` in a terminal in your graph's folder, which `Ctrl-/` (LazyVim) opens.
		- Next you'll see the page you're writing drawn much as Logseq draws it, in a browser beside Neovim, and edit it from there. In this lesson's window, run `:edit! %:h/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___11-See-and-Edit-a-Page-Live-in-a-Browser.md` to open [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/11-See-and-Edit-a-Page-Live-in-a-Browser]] in this window, as at the end of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]].
