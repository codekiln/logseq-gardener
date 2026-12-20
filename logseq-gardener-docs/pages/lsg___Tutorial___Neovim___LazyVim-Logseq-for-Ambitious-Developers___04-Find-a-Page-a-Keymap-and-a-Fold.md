tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim Cheat Sheet]]

- # Tutorial: Find a Page, a Keymap and a Fold
	- ## What You'll Create
		- Nothing new, for the last time. In this last lesson of the Navigate part you'll find your way around a garden too big to read from the top: you'll open a page by its name, find a keymap by what it does, jump to a block by its place in the page's outline, and fold blocks you don't need right now.
		- My journal grows every day, and folds are how I keep it readable. I fold what I'm done with, and Logseq and Neovim both open the page with those blocks still folded.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]] is done, and its last step opened this page in Neovim.
	- ## Learning Goals
		- You'll open any page of the graph by typing part of its name, and a page beside the one you're on.
		- You'll find a keymap when you remember what it does but not its keys.
		- You'll jump to a heading of a long page, and fold and unfold [[lsg/Block]]s the way Logseq does.
	- ## Steps
		- ### Where you are
			- In Neovim, on this page, in Normal mode: the bottom left shows `NORMAL`. The tab bar shows `lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___04-Find-a-Page-a-Keymap-and-a-Fold.md`. You came here with `gd` from the end of lesson 03.
			- Look at the end of this page, under What You've Learned. Each answer is folded: you see the line `Answer` and not the answer under it. You'll unfold one in step 5.
		- ### 1. Find a keymap by what it does
			- Press `<Space>sk`, for **s**earch **k**eymaps ([LazyVim's keymaps](https://www.lazyvim.org/keymaps#general)). A picker lists every keymap with its description.
			- Type `unlinked`. The list keeps `\u`, Unlinked references, the keymap from lesson 03. Press `Esc` to close the picker without running it.
			- I use `<Space>sk` more than any cheat sheet. When I forget a key, I remember what it does, and the description finds it.
		- ### 2. Open a page by its name
			- Press `\p`, for **p**age. `\` is LazyVim's [[lsg/Local-Leader]], as in lesson 03. The command line opens in a box in the middle of the screen with `Lsg page ` already typed, and a menu lists the graph's page names as you type.
			- Type `Cherry`. The first name in the menu is [[Foods/Fruits/Cherry]]. Press `Tab` to put it on the command line, then Enter. You're on the cherry page.
			- `:Lsg page` also makes a page that doesn't exist yet, which you'll use in the Write part.
		- ### 3. Open a page beside this one
			- On the cherry page, press `\P`, the capital of `\p`, for a **P**age beside this one. The command line opens with `Lsg page Foods/Fruits/`, the cherry page's [[lsg/Namespace]] already typed, and the menu lists the pages beside it.
			- Type `Ap`, press `Tab` to complete the name of [[Foods/Fruits/Apple]], then Enter. You're on the apple page.
			- Press `Ctrl-o` twice to come back here: once to the cherry page, and once to this page.
		- ### 4. Jump to a heading of this page
			- Press `<Space>ss`, for **s**earch **s**ymbols ([LazyVim's LSP keymaps](https://www.lazyvim.org/keymaps#lsp)). For a Logseq page, logseq-gardener answers with the page's outline, one line for each block, so a picker lists the blocks of this page.
			- Type `Learned` and press Enter. The cursor is on `## What You've Learned`, near the end of the page. Press `Ctrl-o` to come back.
			- `<Space>sS`, with a capital `S`, searches the names of every page and journal of the graph instead, in a picker with a preview. I use it when I want to read a page before I open it, and `\p` when I know where I'm going.
		- ### 5. Fold and unfold blocks
			- Type `/you're on?$` and press Enter, then `j`. The `$` matches the end of a line, so the search skips this step's text and lands on the first recall question under What You've Learned, and `j` moves down to its folded `Answer`. A search that lands inside a fold opens it ([`:help 'foldopen'`](https://vimhelp.org/options.txt.html#%27foldopen%27)), so I search for the question and step down with `j`, which leaves the fold closed.
			- Press `zo`, for fold **o**pen. The answer appears under `Answer`. Press `zc`, for fold **c**lose, and it's folded again. `za` does whichever of the two the block needs, so it's the one I use. In Vim, `z` starts every fold command; I picture a sheet of paper folded into a z ([`:help fold-commands`](https://vimhelp.org/fold.txt.html#fold-commands)).
			- Look at the line under `Answer` after `zo`: the line `collapsed:: true` is gone, and after `zc` it's back. logseq-gardener writes the fold into the page as Logseq does, so the next time the page opens, in Logseq or in Neovim, the same blocks are folded.
			- Press `zM`, for fold **m**ore. Every block folds, up to the block at the top of the page, and you see this lesson as its title line. logseq-gardener writes `collapsed:: true` under that top block. Press `zR`, for fold **r**educe, and every fold in the window opens.
			- `zO` opens the block under the cursor and every block inside it. `zC` and `zA` close or toggle every fold around the cursor, up to the block at the top of the page, so I rarely use them.
			- You're in the plugin's copy of the docs, so put this page back as it came before you go on: run `:edit!`, which reads the file again and drops your changes ([`:help :edit!`](https://vimhelp.org/editing.txt.html#%3Aedit%21)). The recall answers below are folded again.
	- ## What You've Learned
		- You can find your way around a garden too big to read from the top. `\p` and `\P` open a page by name, `<Space>sk` finds a keymap by what it does, `<Space>ss` jumps to a block of the page, and the `z` keys fold blocks, keeping Logseq's `collapsed::` up to date.
		- Answer from memory, then open the answer to check, now with `za`:
			- How do you open the page beside the one you're on?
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
		- That's the Navigate part. Next you'll write in your own graph. In [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] you open today's journal and capture a thought, with the lesson open beside your editor as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] shows under Read the Lessons Beside Your Editor.
