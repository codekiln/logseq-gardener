tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim Cheat Sheet]]

- # Tutorial: Link a Page, Follow It and Come Back
	- ## What You'll Create
		- A link from today's journal to a page that exists and to a page you make, a new page with a line of its own, and a check from your shell that the files hold what you wrote.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Capture-and-Nest-a-Thought]] is done, with today's journal written. Open the graph and press `\jj`.
	- ## Learning Goals
		- You'll complete a link from the page names the server knows.
		- You'll read a page, follow its link, list what links to it, and return.
		- You'll write every changed page and check the files.
	- ## Steps
		- ### 1. Link a page that exists
			- Move to the end of the nested block, press `A`, and type ` and read [[Install with`. As you type, a menu lists page names that match:
				- ```text
				  - Nest this under it and read [[Install with]]
				     lsg/How To/Install with mise
				  ```
			- The menu matches any part of a name. Press Enter to accept it. The line now reads `[[lsg/How To/Install with mise]]`. Typing `[[` is how Logseq starts a link, and the menu is the server answering "which pages do you know?".
		- ### 2. Link a page that doesn't exist yet
			- Still in insert mode, type ` and plan [[Weekend Plan`. The menu has nothing to offer, and that's fine: in Logseq a link makes the page. Press `Esc`.
		- ### 3. Read the page without leaving
			- With the cursor on `Weekend Plan`, press `K`. A window says the page has no file, where `gd` would open it, and how many places link to it.
			- Move to `lsg/How To/Install with mise` and press `K` again. You'll see the page's first lines. I have no mnemonic for `K`, but Vim has always used it to look up the word under the cursor, and in a graph that word is a page.
		- ### 4. Follow the link
			- Put the cursor back on `Weekend Plan` and press `gd`, for **g**o to **d**efinition. A link is defined by its page. A new tab opens on a page holding one empty bullet. Press `A` and type `Find a quiet hour`.
			- Press `Ctrl-o`, for **o**lder position, to return to the journal.
		- ### 5. See what links to a page
			- Press `gd` on `Weekend Plan` again, then `gr`, for **g**o to **r**eferences. It jumps to the line in the journal that links to this page, because there is exactly one. With more links, a list opens and you choose.
		- ### 6. Write the files and check them
			- `:wall` writes every changed page, the journal and the new one. Quit with `:qa`, then run this in your shell:
				- ```sh
				  git status --short
				  cat journals/$(date +%Y_%m_%d).md
				  cat "pages/Weekend Plan.md"
				  ```
			- You'll see two new files, and each holds what you typed:
				- ```text
				  ?? journals/2026_12_17.md
				  ?? "pages/Weekend Plan.md"
				  - Capture a thought
				  	- Nest this under it and read [[lsg/How To/Install with mise]] and plan [[Weekend Plan]]
				  - Find a quiet hour
				  ```
			- The indent is a tab, as Logseq writes it. `git status` lists only the two files, so the rest of the graph is untouched. If the documentation already had a journal for today, the one you removed in the first lesson, `git status` shows ` M journals/…` for it in place of `??`.
	- ## What You've Learned
		- `[[` completes links, and a link to a page that doesn't exist yet makes the page when you follow it and save. `K` reads, `gd` follows, `Ctrl-o` returns, `gr` lists who links here, and `:wall` writes everything.
		- Answer from memory: Which key goes back? Which lists the links to this page? What does `K` do on a link? The answers are `Ctrl-o`, `gr`, and open a window with the page.
		- Next: [[lsg/Tutorial/Neovim/Follow Links Between Pages]] goes further, using the documentation graph's own links.
