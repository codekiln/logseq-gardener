tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/How To/Edit a Logseq Graph in Neovim]], [[lsg/Ref/Neovim Cheat Sheet]]

- # Tutorial: Follow Links Between Pages in Neovim
	- ## What You'll Create
		- By the end of this lesson you'll have your own practice copy of this documentation garden open in Neovim, and you'll move through it by its links the way you'd click through it in Logseq.
	- ## Prerequisites
		- LazyVim with `lsg`'s Neovim plugin installed, as [[lsg/How To/Edit a Logseq Graph in Neovim]] shows. Your leader key is `<Space>`.
		- [[lsg/Ref/Neovim Cheat Sheet]] open beside Neovim, if you like a list of the keys to glance at.
		- git, and a clone of [codekiln/logseq-gardener](https://github.com/codekiln/logseq-gardener):
			- ```sh
			  git clone https://github.com/codekiln/logseq-gardener.git
			  ```
	- ## Learning Goals
		- You'll check that the language server is reading your garden.
		- You'll read a page in a hover window while staying where you are.
		- You'll follow a page link and an embedded block to where they lead.
		- You'll find your way back with Neovim's jump list.
	- ## Steps
		- ### 1. Make a practice copy of the garden
			- Let's start with a copy you're free to change. Later lessons rename and rewrite pages, and I'd like you to try those without worrying about the real docs. From your clone, run:
				- ```sh
				  cd logseq-gardener
				  git worktree add ../lsg-practice
				  cd ../lsg-practice/logseq-gardener-docs
				  ```
			- Run `ls` and you'll see the garden's folders:
				- ```text
				  assets  journals  logseq  pages
				  ```
			- The `logseq/` folder is what tells the language server it's in a garden. If `K` or `gd` does nothing later in this lesson, quit Neovim, `cd` back into this folder, and open the page again.
		- ### 2. Open the home page and check the server
			- Open the page this site shows first:
				- ```sh
				  nvim pages/lsg.md
				  ```
			- Now press `<Space>cl`, for **c**ode **l**anguage server. A window opens listing the language servers attached to this file. Find `logseq_gardener` in the list. Its root directory should be your practice copy's `logseq-gardener-docs` folder.
			- If you see that, the server is reading your garden. Press `Esc` to close the window.
		- ### 3. Read a page in a hover window
			- Find the heading `Get started`. To read a page without leaving this one, put your cursor anywhere inside `[[lsg/How To/Install with mise]]` and press `K` (that's `Shift+k`).
			- A window opens beside the cursor with the page's title, how many places link to it and its first few lines. Move the cursor and the window closes.
			- I wish I had a mnemonic for `K` to give you, but there isn't one. Here's what helps me remember it: `K` is the key Vim has always used to look up the word under the cursor, and in a garden, the word under the cursor is a page. I use it all the time to decide whether a page is worth opening.
		- ### 4. Follow a link
			- To open that page, keep your cursor on the same link and press `gd`, for **g**o to **d**efinition. If you've used `gd` in code to jump to where a function is defined, it's the same idea: a link is defined by its page.
			- You're now in `pages/lsg___How To___Install with mise.md`. Notice the file name: each `/` of the page title is written as `___`. It looks odd, and you'll be seeing it everywhere from now on.
			- Let's go one page further. At the top of this page, put your cursor on `[[lsg/How To/Install a Release Archive]]` in the `see-also::` line and press `gd`. A page name in a property works just like a link.
		- ### 5. Find your way back
			- To go back to where you were, press `Ctrl-o`, for **o**lder position. You're back on the install page, on the `see-also::` line. Press `Ctrl-o` again, and you're back in `lsg.md`, right on the link you started from.
			- Now press `Ctrl-i` and watch yourself go forward along the same path. Here's the whole trip:
				- ```text
				  lsg.md ──gd──▶ Install with mise ──gd──▶ Install a Release Archive
				  lsg.md ◀──Ctrl-o── Install with mise ◀──Ctrl-o── Install a Release Archive
				  lsg.md ──Ctrl-i──▶ Install with mise ──Ctrl-i──▶ Install a Release Archive
				  ```
			- `Ctrl-o` is the key I press most in a garden. I follow any link that looks interesting, because I know `Ctrl-o` takes me back to where I was reading, one jump at a time.
		- ### 6. Follow an embedded block
			- Back in `lsg.md`, look under `Get started` for the line `{{embed ((23ecf0c0-bef8-45bf-8fa8-26a273de5901))}}`. Right after the closing braces, in grey, you'll see the first line of the block it embeds.
			- Try moving your cursor onto the grey text. The cursor skips right past it, because the text isn't in the file; the server shows it so you can read the block in place.
			- Put your cursor on the id and press `gd`. You land on the install page, on the block that writes `id:: 23ecf0c0-bef8-45bf-8fa8-26a273de5901`.
			- Press `Ctrl-o` to come back to `lsg.md`.
	- ## What You've Learned
		- You can now move through a garden by its links. `<Space>cl` tells you whether the server is reading your garden, `K` reads a page from its link, `gd` follows a link, a page name in a property or a block reference, and `Ctrl-o` and `Ctrl-i` carry you back and forward along the way you came.
		- Before the next lesson, try this on your own: start at `lsg.md`, follow links outward for a while, and get back using only `Ctrl-o`.
		- Keep your practice copy. In the next lesson, we'll use it to find every page that links to the one you're reading. When you're finished with the series, remove the copy with `git worktree remove ../lsg-practice`.
