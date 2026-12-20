tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Follow Links Between Pages in Neovim
	- ## What You'll Create
		- By the end of this lesson you'll have this documentation [[lsg/Graph]] open in your LazyVim, and you'll move through it by its links the way you'd click through it in Logseq. The lesson only reads pages, so you can use the clone you already have.
	- ## Prerequisites
		- LazyVim with `lsg`'s Neovim plugin installed, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] shows, and enough Vim to move around a file. Your leader key is `<Space>`.
		- [[lsg/Ref/Neovim-Cheat-Sheet]] open beside Neovim, if you like a list of the [[lsg/Keymap]]s to glance at.
		- A clone of [codekiln/logseq-gardener](https://github.com/codekiln/logseq-gardener). Mine is a ghq clone; if you don't have one, clone it:
			- ```sh
			  git clone https://github.com/codekiln/logseq-gardener.git
			  ```
	- ## Learning Goals
		- You'll wander a garden by its links the way you'd click through it in Logseq, peeking at a page before you decide to open it.
		- You'll follow a link as deep as you like and always find your way back to where you were reading.
	- ## Steps
		- ### Where you are
			- In a terminal, with no Neovim open. You'll go to the documentation graph in step 1 and open its home page in step 2. If you get lost later, quit with `:qa` and start again from step 1.
		- ### 1. Go to the documentation graph
			- The graph is the `logseq-gardener-docs` folder of your clone:
				- ```sh
				  cd logseq-gardener/logseq-gardener-docs
				  ```
			- Run `ls` and you'll see the garden's folders:
				- ```text
				  assets  journals  logseq  pages
				  ```
			- logseq-gardener looks for this `logseq/` folder to find the garden a page belongs to. If `K` or `gd` does nothing later in this lesson, quit Neovim, `cd` back into this folder, and open the page again.
		- ### 2. Open the home page and check that logseq-gardener reads the graph
			- Open the page this site shows first:
				- ```sh
				  nvim pages/lsg.md
				  ```
			- Now press `<Space>cl` (LazyVim), for **c**ode **l**anguage server. A window opens listing the language servers attached to this file. Find `logseq_gardener` in the list. Its root directory should be your clone's `logseq-gardener-docs` folder.
			- If you see that, logseq-gardener is reading your garden. Press `Esc` to close the window.
		- ### 3. Peek at a page without leaving
			- Find the heading `Get started`. To read a page without leaving this one, in Normal mode, put your cursor anywhere inside `[[lsg/How-To/Install-with-mise]]` and press `K` (LazyVim).
			- A window opens beside the cursor with the page's title, how many places link to it and its first few lines. Move the cursor and the window closes.
			- `K` has no mnemonic; in LazyVim it shows what the thing under the cursor is, and in a garden that thing is a page. I use it all the time to decide whether a page is worth opening.
		- ### 4. Follow a link
			- To open that page, keep your cursor inside `[[lsg/How-To/Install-with-mise]]` and press `gd` (LazyVim), for **g**o to **d**efinition. If you've used `gd` in code to jump to where a function is defined, it's the same idea: a link is defined by its page.
			- You're now in `pages/lsg___How-To___Install-with-mise.md`. Notice the file name: each `/` of the page title is written as `___`. It looks odd, and you'll be seeing it everywhere from now on.
			- Let's go one page further. At the top of this page, put your cursor on `[[lsg/How-To/Install-a-Release-Archive]]` in the `see-also::` line and press `gd`. A page name in a property works just like a link.
		- ### 5. Find your way back
			- To go back to where you were, press `Ctrl-o` (Vim). You're back on the install page, on the `see-also::` line. Press `Ctrl-o` again, and you're back in `lsg.md`, right on the link you started from.
			- Now press `Ctrl-i` (Vim) and watch yourself go forward along the same path. Here's the whole trip:
				- ```text
				  lsg.md ──gd──▶ Install with mise ──gd──▶ Install a Release Archive
				  lsg.md ◀──Ctrl-o── Install with mise ◀──Ctrl-o── Install a Release Archive
				  lsg.md ──Ctrl-i──▶ Install with mise ──Ctrl-i──▶ Install a Release Archive
				  ```
			- `Ctrl-o` is the key I press most in a garden. I follow any link that looks interesting, because I know `Ctrl-o` takes me back to where I was reading, one jump at a time.
		- ### 6. Follow an embedded block
			- Back in `lsg.md`, look under `Get started` for the line `{{embed ((23ecf0c0-bef8-45bf-8fa8-26a273de5901))}}`. Right after the closing braces, in grey, you'll see the first line of the block it embeds.
			- Try moving your cursor onto the grey text. The cursor skips right past it, because the text isn't in the file; logseq-gardener shows it so you can read the block in place.
			- Put your cursor on the id and press `gd`. You land on the install page, on the block that writes `id:: 23ecf0c0-bef8-45bf-8fa8-26a273de5901`.
			- Press `Ctrl-o` to come back to `lsg.md`.
	- ## What You've Learned
		- You can now move through a garden by its links. `<Space>cl` shows whether logseq-gardener is reading your garden, `K` reads a page from its link, `gd` follows a link, a page name in a property or a block reference, and `Ctrl-o` and `Ctrl-i` carry you back and forward along the way you came.
		- Before the next lesson, try this on your own: start at `lsg.md`, follow links outward for a while, and get back using only `Ctrl-o`.
		- You changed no file in this lesson, so there's nothing to clean up.
