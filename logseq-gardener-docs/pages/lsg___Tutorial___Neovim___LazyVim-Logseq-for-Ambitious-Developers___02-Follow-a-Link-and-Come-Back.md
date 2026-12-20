tags:: [[Diataxis/Tutorial]]
alias:: [[lsg/Tutorial/Neovim/Follow Links Between Pages]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim Cheat Sheet]]

- # Tutorial: Follow a Link and Come Back
	- ## What You'll Create
		- You'll leave this page by its links, the way you'd click through a [[lsg/Graph]] in Logseq, and come back to the line you left each time. You only read in this lesson, so the copy of the docs that lazy.nvim downloaded with the plugin stays as it came.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] is done, and its last step opened this page in Neovim.
	- ## Learning Goals
		- You'll read the start of a linked page from where you are, and decide whether to open it.
		- You'll follow links as far as you like, through text, page properties and an embedded [[lsg/Block]], and always find your way back to the line you left.
	- ## Steps
		- ### Where you are
			- In Neovim, on this page, in Normal mode: the bottom left shows `NORMAL`. The tab bar shows `lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___02-Follow-a-Link-and-Come-Back.md`. That's where lesson 01 left you.
			- When you press `gd`, Neovim replaces this lesson with the page you follow. Read each step to its end before you press `gd`, so you know what to look at on the other page and which key brings you back here.
			- If you're reading this in a browser, open this page in Neovim with step 5, Open the next lesson in Neovim, of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]], and carry on from here in Neovim.
		- ### 1. Peek at a page without leaving
			- This sentence ends with a link to the page that shows how to install `lsg` with mise: [[lsg/How To/Install with mise]]
			- Type `/with mise` and press Enter (Vim's search, [`:help /`](https://vimhelp.org/pattern.txt.html#%2F)). The cursor lands inside that link. Press `n` if it lands anywhere else in the page first.
			- Press `K`. A window opens beside the cursor with the page's title, how many places link to it and its first lines. Move the cursor and the window closes.
			- `K` comes from Vim, where it looks up the word under the cursor ([`:help K`](https://vimhelp.org/various.txt.html#K)). On a page of your graph, Neovim hands `K` to logseq-gardener ([`K-lsp-default`](https://neovim.io/doc/user/lsp.html#K-lsp-default)), which shows the page the link names. `K` has no mnemonic; I remember it as the key I press before I decide whether to go.
		- ### 2. Follow the link and come back
			- Put the cursor back inside [[lsg/How To/Install with mise]] in step 1 and press `gd`, for **g**o to **d**efinition. In code, `gd` jumps to where a function is defined ([LazyVim's LSP keymaps](https://www.lazyvim.org/keymaps#lsp)); on a link, logseq-gardener opens the page the link names.
			- You're now on the install page, and the tab bar shows `lsg___How To___Install with mise.md`. Each `/` of the page title is written `___` in the file name. Look at the heading at the top, `# How To Install with mise`, then press `Ctrl-o`.
			- `Ctrl-o` takes you back to where you were, on the link in step 1. Vim keeps a list of the places you jumped from, the jump list, and `Ctrl-o` goes back through it one jump at a time ([`:help CTRL-O`](https://vimhelp.org/motion.txt.html#CTRL-O)). I think of it as **o**ut, back out of where I went.
		- ### 3. Follow a page named in a property
			- The first lines of this page are its properties. The `see-also::` line names [[lsg/Ref/Neovim Cheat Sheet]], a page that lists the keymaps in tables.
			- Press `gg` (Vim, [`:help gg`](https://vimhelp.org/motion.txt.html#gg)) to go to the first line, type `/Cheat` and press Enter. The cursor lands inside `[[lsg/Ref/Neovim Cheat Sheet]]` on the `see-also::` line. Press `gd`. A page name in a property is a link like any other.
			- On the cheat sheet, find the heading `## Move between pages` and its first row, `Read a page or block in a hover window`, which is `K` from step 1. Then press `Ctrl-o` to come back to the `see-also::` line.
			- Type `/Follow an embedded` and press Enter to reach step 4.
		- ### 4. Follow an embedded block
			- The line that starts `{{embed` embeds the block of the install page that holds the install command. In Neovim you see the embed's id and, after the closing braces, the first line of that block in grey. On the website, the whole block appears in its place.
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
					- `K`, the key Vim uses to look up the word under the cursor; in a graph it shows the linked page.
			- Where does `gd` take you from a page name in `see-also::`?
				- Answer
				  collapsed:: true
					- To that page, as from any link.
			- How do you get back to the line you followed a link from?
				- Answer
				  collapsed:: true
					- `Ctrl-o`, back along Vim's jump list; `Ctrl-i` goes forward again.
		- Before you go on, try it on your own: follow links outward from this page for a while, and get back here using only `Ctrl-o`.
		- Next you'll write in your own graph: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] opens today's journal and has you capture a thought. Open it beside your editor, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] shows under Read the Lessons Beside Your Editor. Lessons 03, See What Links Here, and 04, Find a Page, a Keymap and a Fold, will come between this lesson and lesson 05 once they're written.
