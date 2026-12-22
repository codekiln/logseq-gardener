tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Find a Page, a Keymap and a Fold
	- ## What You'll Create
		- You'll make nothing in this lesson; it ends the Navigate part. You'll open a page by its name, find a keymap by what it does, jump to a heading of a long page, fold the blocks you don't need right now, and zoom into the one you do.
		- My journal grows every day, and folds are how I keep it readable. I fold what I'm done with, and Logseq and Neovim both open the page with those blocks still folded.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]] is done, and its last step opened this page in Neovim.
	- ## Learning Goals
		- You'll open any page of the graph by typing part of its name, or another page in the same namespace as the one you're on.
		- You'll find a keymap when you remember what it does but not its keys.
		- You'll jump to a heading of a long page, fold and unfold [[lsg/Block]]s the way Logseq does, and zoom into one block.
	- ## Steps
		- ### Where you are
			- In Neovim, on this page, in Normal mode: the bottom left shows `NORMAL`. The tab bar shows `lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___04-Find-a-Page-a-Keymap-and-a-Fold.md`. You came here with `gd` from the end of lesson 03.
			- Look at the end of this page, under What You've Learned. Each answer is folded: you see the line `Answer` and not the answer under it. You'll unfold one in step 5.
		- ### 1. Find a keymap by what it does
			- Press `<Space>sk`, for **s**earch **k**eymaps ([LazyVim's keymaps](https://www.lazyvim.org/keymaps#general)). A picker lists every keymap with its description.
			- Type `unlinked`. The first keymap in the list is `\u`, Unlinked references, from [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]], and the window on the right shows its details:
				- ```text
				  ╭───────────────── Keymaps ──────────────────╮╭────────────────────────────────────╮
				  │ unlinked                                   ││ {                                  │
				  │────────────────────────────────────────────││   desc = "Unlinked references",    │
				  │ n \u         <Cmd>Lsg unlinked<CR> Unli…   ││   lhs = "\\u",                     │
				  │ n <Space>uL  callback        Toggle Rel…   ││   mode = "n",                      │
				  │ n <Space>uh  callback        Toggle Inl…   ││   rhs = "<Cmd>Lsg unlinked<CR>",   │
				  │ …                                          ││ }                                  │
				  ╰────────────────────────────────────────────╯╰────────────────────────────────────╯
				  ```
			- Press `Esc` twice to close the picker without running `\u`: the first press leaves Insert mode in the picker's search line, and the second closes the picker.
			- I use `<Space>sk` more than any cheat sheet. When I forget a key, I type what it does, and the picker lists the keymaps whose description matches.
		- ### 2. Open a page by its name
			- Press `\p`, for **p**age. `\` is LazyVim's [[lsg/Local-Leader]], as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]]. The command line opens in a box in the middle of the screen with `Lsg page ` already typed, and a menu lists the graph's page names as you type.
			- Type `Cherry`. The first name in the menu is [[Foods/Fruits/Cherry]]. Press `Tab` to put it on the command line, then Enter. You're on the cherry page.
			- `:Lsg page` also makes a page that doesn't exist yet, which you'll use in the Write part.
		- ### 3. Open another page in the same namespace
			- On the cherry page, press `\P`, the capital of `\p`, for a **P**age with the same **P**arent. The command line opens with `Lsg page Foods/Fruits/`, the cherry page's [[lsg/Namespace]] already typed, and the menu lists the other pages in it.
			- Type `Ap`, press `Tab` to complete the name of [[Foods/Fruits/Apple]], then Enter. You're on the apple page.
			- Press `Ctrl-o` twice to come back here, as you did in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]: once to the cherry page, and once to this page.
		- ### 4. Jump to a heading of this page
			- Press `<Space>ss`, for **s**earch **s**ymbols ([LazyVim's LSP keymaps](https://www.lazyvim.org/keymaps#lsp)). A picker lists the blocks of this page, one line for each.
			- Type `Learned` and press Enter. The cursor is on `## What You've Learned`, near the end of the page. Press `Ctrl-o` to come back.
			- `<Space>sS`, with a capital `S`, searches the names of every page and journal of the graph instead, in a picker with a preview. I use it when I want to read a page before I open it, and `\p` when I know where I'm going.
		- ### 5. Fold and unfold blocks
			- Press `G`, then `k`. The cursor is on the folded `Answer` under the last recall question, which asks what `zc` changes besides the window.
			- Press `zo`, for fold **o**pen. The answer appears, and the line `collapsed:: true` under `Answer` is gone: logseq-gardener removed it from the page. Press `zc`, for fold **c**lose, and the answer folds again. logseq-gardener has written `collapsed:: true` back inside the fold, so the next time the page opens, in Logseq or in Neovim, the answer is folded.
			- `za` opens a closed fold and closes an open one. I know no mnemonic for its `a`; it's the fold key I use most, because I don't have to check which state the fold is in. A click on the line number beside the block does the same as `za` in LazyVim, and logseq-gardener writes or removes `collapsed:: true` for a click as it does for a key. In Vim, `z` starts every fold command; I picture a sheet of paper folded into a z ([`:help fold-commands`](https://vimhelp.org/fold.txt.html#fold-commands)).
			- Press `zM`, for fold **m**ore. Every block folds into the line `- # Tutorial: Find a Page, a Keymap and a Fold`, the page's properties fold into the `tags::` line above it, and logseq-gardener writes `collapsed:: true` under the title line. Press `zR`, for fold **r**educe, and every fold in the window opens.
			- A capital letter makes a fold key work on every level at once: `zO` opens the block under the cursor and every block inside it, and `zC` and `zA` close or toggle every fold around the cursor, up to the block at the top of the page ([`:help zO`](https://vimhelp.org/fold.txt.html#zO)). I rarely want that much folded at once.
			- You're in the plugin's copy of the docs, so put this page back as it came before you go on: run `:edit!`, which reads the file again and drops your changes ([`:help :edit!`](https://vimhelp.org/editing.txt.html#%3Aedit%21)). The recall answers under What You've Learned are folded again.
		- ### 6. Zoom into one block
			- Press `<Space>ss`, type `Learned` and press Enter, as in step 4. The cursor is on `## What You've Learned`.
			- Press `\z`, for **z**oom. The window shows only What You've Learned and the blocks under it. One line above it shows the page's name, then `› # Tutorial: Find a Page, a Keymap and a Fold`, the block it sits in, as Logseq's breadcrumb does after you click a bullet or press `Alt-Right` ([Logseq's zoom keys](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L349-L353)). The rest of the page is folded away, and the file hasn't changed. The `z` is the letter every Vim fold key starts with, and a zoom is a fold around everything but one block.
			- Press `\Z`, the capital, to zoom out one level, as Logseq's `Alt-Left` does. You're zoomed into `# Tutorial: Find a Page, a Keymap and a Fold`, which holds the whole lesson. Press `\Z` again, and the window shows the whole page, properties and all. `:Lsg zoom` and `:Lsg zoom out` do the same from the command line.
			- I zoom into one heading of a long journal when I want to work on it without the rest scrolling past. Edits in a zoom go straight to the page, and the fold keys work inside it as before. The zoom belongs to the window, so a split beside it can show the whole page.
	- ## What You've Learned
		- You can find your way around a garden too big to read from the top. `\p` and `\P` open a page by name, `<Space>sk` finds a keymap by what it does, `<Space>ss` jumps to a heading of the page, the `z` keys fold blocks, keeping Logseq's `collapsed::` up to date, and `\z` and `\Z` zoom into one block and out again.
		- Answer from memory, then press `za` on an `Answer` to check. `za` changes this page the way `zo` does, so run `:edit!` again when you've checked them.
			- How do you open another page in the same namespace as the one you're on?
				- Answer
				  collapsed:: true
					- `\P`, which types the page's namespace after `:Lsg page `.
			- Which keymap finds a keymap by its description?
				- Answer
				  collapsed:: true
					- `<Space>sk`, for **s**earch **k**eymaps.
			- What does `zc` change besides the window?
				- Answer
				  collapsed:: true
					- The page: logseq-gardener adds `collapsed:: true` under the block, as Logseq does.
		- That's the Navigate part. From here on you write in your own graph, with each lesson in a split beside it. Quitting Neovim closes this page, so read these commands before you run `:qa`. Quit Neovim with `:qa`, and in your graph's folder open a page with `nvim pages/your-page.md`. Then open lesson 05 on the right, from the plugin's copy of the docs, with `:vsplit ~/.local/share/nvim/lazy/logseq-gardener/logseq-gardener-docs/pages/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___05-Capture-and-Nest-a-Thought.md`, and keep it there with `:setlocal winfixbuf`. In [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] you open today's journal and capture a thought.
