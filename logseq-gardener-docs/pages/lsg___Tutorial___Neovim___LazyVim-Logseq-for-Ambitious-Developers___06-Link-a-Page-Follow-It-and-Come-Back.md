tags:: [[Diataxis/Tutorial]]
alias:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-Link-a-Page-Follow-It-and-Come-Back]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Link a Page, Follow It and Come Back
	- ## What You'll Create
		- A link from today's journal to a page that exists and to a page you make, a new page with a [[lsg/Block]] of its own, and a check from your shell that the files contain what you wrote.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] is done, and you saved today's journal at its end. Open a page of your graph and press `\jj` (logseq-gardener) to open today's journal.
	- ## Learning Goals
		- You'll link your thoughts to pages you already have, picking the name from a list as you type, so you never mistype a page.
		- You'll start a new page just by naming it in a link, the moment the idea comes up.
		- You'll peek at a linked page without losing your place, jump into it, come back, and see every page that mentions it.
	- ## Steps
		- ### Where you are
			- In Neovim, in your graph's folder, with today's journal open, in Normal mode: the bottom left shows `NORMAL`. If it shows `INSERT`, press `Esc`. The tab bar shows today's date, and the journal ends with the blocks you wrote in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]:
				- ```text
				    2026_12_17.md
				  - Capture a thought
				  │ - Nest this under it
				  - Keep a long thought in one block, even when it runs past the right edge of
				    the window
				  ```
			- If you read the lessons in a LazyVim split, this lesson is in the right window, and your cursor is in the left one. Press `Ctrl-w h` (Vim) if it isn't.
			- If your screen shows something else, open Neovim in your graph and press `\jj` (logseq-gardener) to open today's journal:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
			- If the blocks from lesson 05 are gone, write `- Capture a thought` and `- Nest this under it` again at the end of the journal, with `- Nest this under it` nested under it with `Tab`.
		- ### 1. Link a page that exists
			- Think of a page you know is in your graph. Put the cursor on the line `- Nest this under it`, press `A`, and type ` and read [[` and the first few letters of that page's name. As you type, a menu lists the pages whose names match:
				- ```text
				  - Nest this under it and read [[Install with]]
				     lsg/How-To/Install-with-mise
				  ```
			- That's what typing ` and read [[Install with` shows in the practice graph.
			- The menu lists every page whose name contains what you typed, anywhere in the name. Press Enter (LazyVim, blink.cmp) to accept the page. While the completion menu is open, Enter picks an entry instead of starting a new block. The line now ends in the page's full name, such as `[[lsg/How-To/Install-with-mise]]`. Keep this link; you'll preview its page in step 3. Typing `[[` is how Logseq starts a link, and logseq-gardener fills the menu with the pages of your graph.
			- If the menu shows words from the page and no page names, you've hit [Issue #1194 · `[[` completion lists buffer words and no page names after `\jj` on a small graph](https://github.com/codekiln/logseq-gardener/issues/1194). Type the rest of the page's name and close the link with `]]`. The later steps work the same on a link you typed in full.
		- ### 2. Link a page that doesn't exist yet
			- Still in Insert mode, type ` and plan [[Weekend Plan`. The completion menu that drops down shows no entries, because no page has that name yet. That's expected: in Logseq, linking to a name is how you make a new page. Keep this link too; steps 3 to 6 use it. Press `Esc` to go back to Normal mode. If your graph already has a page named `Weekend Plan`, use a name it doesn't have.
		- ### 3. Preview a page without leaving
			- The line now has both links. In the practice graph it reads like this, with `^` marking where to put the cursor, anywhere inside the second link's name:
				- ```text
				  - Nest this under it and read [[lsg/How-To/Install-with-mise]] and plan [[Weekend Plan]]
				                                                                              ^
				  ```
			- If a link is missing, press `A` at the end of the line and type it again: ` and read [[` and a page name for the first, ` and plan [[Weekend Plan` for the second.
			- In Normal mode, with the cursor inside `Weekend Plan`, press `K`, which [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]] covers. In Insert mode, `K` would just type a K. A window opens. It shows that the page has no file yet, where `gd` would create it, and how many places link to it.
			- Move the cursor inside the first link's name, the page you picked in step 1, and press `K` again:
				- ```text
				  - Nest this under it and read [[lsg/How-To/Install-with-mise]] and plan [[Weekend Plan]]
				                                      ^
				  ```
			- You'll see the page's first lines.
		- ### 4. Follow the link
			- Put the cursor back inside `Weekend Plan` and press `gd`, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. A new tab opens on `Weekend Plan`, with one empty bullet. Press `A` and type `Find a quiet hour`.
			- Press `Esc` to go back to Normal mode, then `Ctrl-o` to return to the journal.
		- ### 5. See what links to a page
			- Press `gd` on `Weekend Plan` again, then `gr`, which [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]] covers. It jumps to the line `- Nest this under it and read … [[Weekend Plan]]` in today's journal, because that's the only place that links to `Weekend Plan`. With more links, a list opens and you choose.
		- ### 6. Copy the link and see what else you can do with it
			- Put the cursor inside `Weekend Plan` again and type `yar` (logseq-gardener). Vim reads it as **y**ank **a**round **r**eference: `a` takes the whole object, and `r` is the object lsg adds for a link, named for what Logseq calls a link, a page reference. LazyVim flashes `[[Weekend Plan]]` to show what it copied, and `p` would paste it, as with any yank. `yir`, **i**nside, copies only `Weekend Plan`.
			- To reach a link without aiming the cursor, press `gg` to go to the top of the journal, then `]r` (logseq-gardener), next **r**eference, the same `r` as in `yar`. The cursor jumps to the first link and selects all of it, as `var` would. Press `]r` again for the following link, or `[r` to go back one. Past the last link it wraps to the first and says so, as `n` does after a search. The selection is ready for an operator, so `y` copies the link, and `Esc` leaves the cursor on it, where `gd` follows it.
			- Press `\yl` (logseq-gardener), **y**ank **l**ink. `\` is LazyVim's [[lsg/Local-Leader]], where logseq-gardener's keys start. A message at the top right says `Copied [[Weekend Plan]]`. On a tag such as `#weekend`, `\yl` copies `[[weekend]]`, so the text you paste links the page instead of tagging the block.
			- Now press `\l` (logseq-gardener), for **l**ink. A menu lists what you can do with this link, and each entry ends with its own key: `gd` to open it, `gr` for references, `K` for the hover, `<leader>cr` to rename the page, `\yl` to copy it. Press `Esc` to close it. I open this menu when I've forgotten a key, read the key, and press the key itself the next time.
		- ### 7. Save and check the files
			- Save all your changes at once with `:wall` (Vim), the journal and the new page together. Quit with `:qa` (Vim), then run this in your shell:
				- ```sh
				  git status --short
				  cat journals/$(date +%Y_%m_%d).md
				  cat "pages/Weekend Plan.md"
				  ```
			- In the practice graph, you'll see two new files, and each contains what you typed:
				- ```text
				  ?? journals/2026_12_17.md
				  ?? "pages/Weekend Plan.md"
				  - Capture a thought
				  	- Nest this under it and read [[lsg/How-To/Install-with-mise]] and plan [[Weekend Plan]]
				  - Find a quiet hour
				  ```
			- In [[lsg/Logseq-Markdown]], a tab indents a child block under its parent, so the line of `Nest this under it` starts with one tab.
			- In your own graph, `git status` also lists anything else you had changed, today's journal shows ` M` if it had a file before, and the journal keeps the blocks you wrote earlier. If your graph isn't a git repository, the two `cat` lines show the same thing.
			- The blocks and the new page are ordinary parts of your graph now. Keep them, or delete the blocks and run `rm "pages/Weekend Plan.md"`.
	- ## What You've Learned
		- Typing `[[` brings up your graph's page names as you type a link. To make a new page, link to a name no page has, follow the link with `gd`, type a block and save. `K` previews, `gd` follows, `Ctrl-o` returns, `yar` copies the link, `]r` and `[r` step between links, `\l` lists everything you can do with it, and `:wall` saves everything.
		- Answer from memory, then open the answer to check:
			- What does `K` do on a link?
				- Answer
				  collapsed:: true
					- It opens a window with the page's first lines, or a note that the page has no file yet.
			- How do you copy the whole link under the cursor?
				- Answer
				  collapsed:: true
					- `yar` (logseq-gardener), **y**ank **a**round **r**eference, or `\yl` to copy it as a page reference.
			- What makes a new page's file appear?
				- Answer
				  collapsed:: true
					- Following the link with `gd`, typing in the new page, and saving with `:wall`.
		- Next is lesson 07, Tag and Reference Blocks, which isn't written yet. [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] lists the lessons as they're written.
