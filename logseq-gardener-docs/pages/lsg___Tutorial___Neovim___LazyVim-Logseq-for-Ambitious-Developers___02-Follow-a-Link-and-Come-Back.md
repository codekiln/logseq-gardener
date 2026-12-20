tags:: [[Diataxis/Tutorial]]
alias:: [[lsg/Tutorial/Neovim/Follow Links Between Pages]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim Cheat Sheet]]

- # Tutorial: Follow a Link and Come Back
	- ## What You'll Create
		- Nothing new, on purpose. This is the first lesson of the Navigate part, and you'll read this page in Neovim and move from it through this documentation [[lsg/Graph]] by its links, the way you'd click through it in Logseq. You save nothing, so the copy of the graph that lazy.nvim downloaded with the plugin stays as it was.
		- I read a garden this way most days: I follow a link that looks interesting, read a little, and come back to where I was.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] is done, and its last step opened this page in Neovim.
	- ## Learning Goals
		- You'll read a linked page without leaving the one you're on, and decide whether it's worth opening.
		- You'll follow links as far as you like, through text, page properties and embedded blocks, and always find your way back to the line you left.
	- ## Steps
		- ### Where you are
			- In Neovim, on this page, in Normal mode: the bottom left shows `NORMAL`. The tab bar shows `lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___02-Follow-a-Link-and-Come-Back.md`. That's where lesson 01 left you.
			- In this lesson the page you read is also the page you move from. Each step says what to look at before a key takes you away, and how to come back, so you won't need the lesson while you're on the other page.
			- If you're reading this in a browser instead, open the page in Neovim as the last step of lesson 01 shows, and come back to this step there.
		- ### 1. Peek at a page without leaving
			- The link at the end of this sentence goes to the page that installs `lsg`: [[lsg/How To/Install with mise]]
			- Type `/with mise` and press Enter (Vim's search, [`:help /`](https://vimhelp.org/pattern.txt.html#%2F)). The cursor lands inside that link. Press `n` if it lands anywhere else in the page first.
			- Press `K`. A window opens beside the cursor with the page's title, how many places link to it and its first lines. Move the cursor and the window closes.
			- `K` comes from Vim, where it looks up the word under the cursor ([`:help K`](https://vimhelp.org/various.txt.html#K)). When a language server is attached, Neovim maps `K` to the server's hover ([`K-lsp-default`](https://neovim.io/doc/user/lsp.html#K-lsp-default)), and in a garden the server answers with the page a link names. It has no mnemonic; I remember it as the key I press before I decide whether to go.
		- ### 2. Follow the link and come back
			- Put the cursor back inside [[lsg/How To/Install with mise]] in step 1 and press `gd`, for **g**o to **d**efinition. LazyVim maps `gd` to the language server's definition ([LazyVim's LSP keymaps](https://www.lazyvim.org/keymaps#lsp)), and a link is defined by its page.
			- You're now on the install page, and the tab bar shows `lsg___How To___Install with mise.md`. Each `/` of the page title is written `___` in the file name. Look at the heading at the top, `# How To Install with mise`, then press `Ctrl-o`.
			- `Ctrl-o` takes you back to where you were, on the link in step 1. Vim keeps a list of the places you jumped from, the jump list, and `Ctrl-o` goes back through it one jump at a time ([`:help CTRL-O`](https://vimhelp.org/motion.txt.html#CTRL-O)). I think of it as **o**ut, back out of where I went.
		- ### 3. Follow a page named in a property
			- The first lines of this page are its properties. The `see-also::` line names [[lsg/Ref/Neovim Cheat Sheet]], a page that lists the keymaps in tables.
			- Press `gg` (Vim, [`:help gg`](https://vimhelp.org/motion.txt.html#gg)) to go to the first line, type `/Cheat` and press Enter. The cursor lands inside `[[lsg/Ref/Neovim Cheat Sheet]]` on the `see-also::` line. Press `gd`. A page name in a property is a link like any other.
			- On the cheat sheet, find the heading `## Move between pages` and its first row, `Read a page or block in a hover window`, which is `K` from step 1. Then press `Ctrl-o` to come back to the `see-also::` line.
			- Type `/4\. Follow` and press Enter to come back to the next step.
		- ### 4. Follow an embedded block
			- The next block embeds a block of the install page, the one that holds the install command. In Neovim it shows the embed's id, and after the closing braces, in grey, the first line of the block it embeds. On the site, the block itself shows in its place.
				- {{embed ((23ecf0c0-bef8-45bf-8fa8-26a273de5901))}}
			- Move the cursor onto the grey text. The cursor skips past it, because the text isn't in the file; logseq-gardener draws it so you can read the block where it's embedded.
			- Put the cursor on the id, `23ecf0c0-bef8-45bf-8fa8-26a273de5901`, and press `gd`. You land on the install page, on the block the id names, which starts with `Install` and holds the install command. Press `Ctrl-o` to come back to the embed.
		- ### 5. Go forward again
			- Press `Ctrl-i` ([`:help CTRL-I`](https://vimhelp.org/motion.txt.html#CTRL-I)). You're back on the install page's block: `Ctrl-i` goes forward along the jump list, the way `Ctrl-o` went back. Press `Ctrl-o` to return to the embed.
			- Here's the whole trip of steps 2 to 5:
				- ```text
				  this lesson ──gd──▶ Install with mise    ──Ctrl-o──▶ this lesson
				  this lesson ──gd──▶ Neovim Cheat Sheet   ──Ctrl-o──▶ this lesson
				  this lesson ──gd──▶ the embedded block   ──Ctrl-o──▶ this lesson
				              ◀─Ctrl-o──  ──Ctrl-i─▶  walk the same list back and forth
				  ```
			- `Ctrl-o` is the key I press most in a garden. I follow any link that looks interesting, because I know `Ctrl-o` brings me back.
	- ## What You've Learned
		- You can move through a garden by its links. `K` reads a page from its link, `gd` follows a link, a page name in a property or an embedded block, and `Ctrl-o` and `Ctrl-i` carry you back and forward along the way you came.
		- Answer from memory, then open the answer to check:
			- Which key shows a linked page without leaving yours?
				- Answer
				  collapsed:: true
					- `K`, Vim's lookup key, which Neovim gives to the language server's hover.
			- Where does `gd` take you from a page name in `see-also::`?
				- Answer
				  collapsed:: true
					- To that page, as from any link.
			- How do you get back to the line you followed a link from?
				- Answer
				  collapsed:: true
					- `Ctrl-o`, back along Vim's jump list; `Ctrl-i` goes forward again.
		- Before you go on, try it on your own: follow links outward from this page for a while, and get back here using only `Ctrl-o`.
		- Next in the Navigate part are lesson 03, See What Links Here, and lesson 04, Find a Page, a Keymap and a Fold, which aren't written yet. The next written lesson starts the Write part in your own graph: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]. Read it beside your editor, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] shows under Read the Lessons Beside Your Editor.
