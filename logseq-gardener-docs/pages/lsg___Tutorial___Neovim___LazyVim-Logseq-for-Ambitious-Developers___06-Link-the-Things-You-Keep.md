tags:: [[Diataxis/Tutorial]]
alias:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-Link-a-Page-Follow-It-and-Come-Back]], [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-a-Page-Follow-It-and-Come-Back]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Link the Things You Keep
	- ## What You'll Create
		- A block in today's [[lsg/Journal]] that links a project you keep and a person you work with, a block nested under it that links a page you picked by typing its name one part at a time, and a new page for the person, saved as its own file.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] is done, and it ended with today's journal in the left window and this lesson in the right one.
	- ## Learning Goals
		- You'll connect a day's thought to the project it moves forward and the person it involves, so the project's page and the person's page each gather every day that mentions them.
		- You'll pick a page's name from your [[lsg/Graph]] as you type it, narrowing one part of the name at a time, so a link never points at a misspelled page.
		- You'll start a page for someone new just by naming them, the moment they come up.
	- ## Steps
		- ### Where you are
			- In Neovim, in your graph's folder, with today's journal in the left window and this lesson in the right one. Press `Ctrl-w h` (Vim) to move to the left window, in Normal mode: the bottom left of the screen shows `NORMAL`. If it shows `INSERT`, press `Esc`. The journal ends with the blocks you wrote in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]:
				- ```text
				  - Capture a thought
				  │ - Nest this under it
				  - Keep a long thought in one block, even when it runs past the right edge of
				    the window
				  ```
			- If today's journal has other blocks too, that's fine: this lesson adds its blocks at the end.
			- If your screen shows something else, quit with `:qa` (Vim) and open the two windows again:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
				- In Neovim, run `:vsplit ~/.local/share/nvim/lazy/logseq-gardener/logseq-gardener-docs/pages/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___06-Link-the-Things-You-Keep.md` (Vim), then `:setlocal winfixbuf` (Neovim), then press `Ctrl-w h` (Vim) and `\jj` (logseq-gardener) to open today's journal.
		- ### 1. Link a project you keep
			- Think of a project you keep a page for in your graph, such as a piece of work or a house repair. In the practice graph, use [[lsg]], the page for logseq-gardener itself.
			- Press `G` (Vim) to go to the last line of the journal, then `o` (logseq-gardener) to start a new block below it. When the new bullet is indented, press `Shift-Tab` (logseq-gardener) until it reaches the left edge, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]].
			- You're in Insert mode. Type `Plan the next step for [[` and the first letters of your project's name. LazyVim's mini.pairs types the closing `]]` for you ([LazyVim's coding plugins](https://www.lazyvim.org/plugins/coding)), and a completion menu opens under the line with the pages whose names match what you typed. In the practice graph, typing `[[lsg` shows:
				- ```text
				  - Plan the next step for [[lsg]]
				                             lsg
				                             lsg/Ref
				                             lsg/Block
				                             lsg/Graph
				  ```
			- Typing `[[` is how Logseq starts a link to a page ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2972-L2985)), and in LazyVim logseq-gardener fills the completion menu with the pages of your graph. The menu is blink.cmp's, LazyVim's completion plugin ([LazyVim's coding plugins](https://www.lazyvim.org/plugins/coding)), and in dimmed text after the cursor blink.cmp previews the rest of the first entry's name.
			- The first entry is selected. When it's your project, press Enter (LazyVim, blink.cmp) to pick it. When it isn't, press `Ctrl-n` (blink.cmp) to move down to it, then Enter ([blink.cmp's keymaps](https://cmp.saghen.dev/configuration/keymap)). While the menu is open, Enter picks an entry instead of starting a new block. The line now reads `- Plan the next step for [[lsg]]`, with the cursor after the closing `]]`.
			- blink.cmp remembers the entries you pick and moves them up the menu the next time ([blink.cmp's frecency](https://cmp.saghen.dev/configuration/fuzzy)), so in your own graph the order changes as you use it.
			- I link the project because of what it gives me later: `gr` on the project's page lists every block that links it, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]], so a year from now the project's page still leads me back to this day.
		- ### 2. Link a person who has no page yet
			- Think of a person you work with on that project. Still in Insert mode, type ` with [[Person/` and their name. The practice graph uses a person called Sam Rivera:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam Rivera]]
				  ```
			- While you type `Person/`, the completion menu may list pages whose names hold those letters in order, such as this book's lesson pages. When your graph already has a page under `Person/`, it comes first. By the time you've typed a name no page has, the completion menu shows no entries.
			- That's how Logseq makes a page: you link to a name, and the name becomes a page. The `Person/` in front puts the page in the `Person` [[lsg/Namespace]], so all the people you keep sort together, and `\h` (logseq-gardener), for **h**ierarchy, on the page `Person` lists them, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]]. `\` is LazyVim's [[lsg/Local-Leader]], which starts logseq-gardener's keymaps. If your graph already keeps people under another name, such as `People/`, use that one.
			- Press `Esc` to go back to Normal mode. Keep this link; you'll open the person's page in step 4.
		- ### 3. Complete a page name part by part
			- In a big graph, many pages share the start of their names. You can pick one by typing its name a part at a time, from the namespace down. In the practice graph, the install pages sit under [[lsg/How-To]], under [[lsg]].
			- Press `A` (Vim) to go back to the end of the line in Insert mode, press Enter to start a new block, and press `Tab` (logseq-gardener) to nest it under the line with the two links. Type `Read [[lsg/`. The completion menu lists [[lsg]] and the pages under it:
				- ```text
				  │ - Read [[lsg/]]
				              lsg
				              lsg/Ref
				              lsg/Block
				              lsg/Graph
				  ```
			- Type `How`. The menu narrows to [[lsg/How-To]] and the pages under it. On the right of [[lsg/How-To]], the menu shows the word namespace, because other pages sit under it:
				- ```text
				  │ - Read [[lsg/How]]
				                    lsg/How-To                    namespace
				                    lsg/How-To/Run-a-Release
				                    lsg/How-To/Use-the-Rust-SDK
				  ```
			- Type `-To/Ins`. The menu narrows to the pages under [[lsg/How-To]] that match, with the install pages first and [[lsg/How-To/Install-with-mise]] at the top:
				- ```text
				  │ - Read [[lsg/How-To/Ins]]
				                           lsg/How-To/Install-with-mise
				                           lsg/How-To/Install-a-Release-Archive
				  ```
			- Press Enter to pick it, type ` first`, and press `Esc`. In your own graph, do the same with a namespace you keep, such as your projects or the `Person/` you started in step 2. Your journal now ends with:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam Rivera]]
				  │ - Read [[lsg/How-To/Install-with-mise]] first
				  ```
		- ### 4. Start the person's page
			- Put the cursor inside the person's link: press `k` (Vim) to go up to the line with the two links, `0` (Vim) to go to its start, and `f` (Vim) followed by the first letter of the person's name, such as `fS` for Sam:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam Rivera]]
				                                                 ^
				  ```
			- Press `K`, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. A window opens under the cursor:
				- ```text
				  Person/Sam Rivera

				  This page has no file. Go to definition opens pages/Person___Sam Rivera.md.

				  1 reference
				  ```
			- The `1 reference` is the link in your journal: the page exists because a block links it, and it gets a file once you write in it. Press `Esc` to close the window, then `gd`, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. The window shows the new page with one empty bullet, and the tab bar shows `Person___Sam Rivera.md`: each `/` of the page's name becomes `___` in its file name, as it did in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]].
			- In the practice graph, logseq-gardener shows a message beside the bullet: the page name isn't URL-safe, because it has a space. This documentation graph is published as a website, so its `config.edn` turns on a check for hyphenated page names, as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] describes. In your own graph the check is off unless you turn it on.
			- Press `A` and type `Works with me on [[` and your project's name. In the practice graph, the menu now lists [[lsg/How-To/Install-with-mise]] first and [[lsg]] second, because blink.cmp moved up the page you picked last, in step 3. Press `Ctrl-n` to move down to your project, and Enter to pick it. Now the project's page has two blocks that link it: one in today's journal and one on the person's page.
			- Press `Esc` to go back to Normal mode, then `Ctrl-o` to come back to the journal, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. The cursor is back inside the person's link.
		- ### 5. Step from link to link
			- Press `0` to go to the start of the line, then `]r` (logseq-gardener), for next **r**eference: Logseq calls a link to a page a page reference. The cursor jumps to `[[lsg]]` and selects all of it, and the bottom left shows `VISUAL`. Press `]r` again, and the selection moves to the person's link; once more, and it moves to `[[lsg/How-To/Install-with-mise]]` on the next line. Press `[r` (logseq-gardener) to go back one link, to the person's.
			- `]` and `[` are LazyVim's keys for next and previous, as `]b` and `[b` go to the next and previous buffer ([LazyVim's keymaps](https://www.lazyvim.org/keymaps#general)). Past the last link, `]r` goes round to the first, as `n` does after a search ([`:help 'wrapscan'`](https://vimhelp.org/options.txt.html#%27wrapscan%27)).
			- The selection is ready for an operator, so `y` would copy the link. Press `Esc` to go back to Normal mode with the cursor on the person's link. I use `]r` most on a long block, where aiming the cursor at a link takes longer than stepping to it.
		- ### 6. Copy a link with `ar` and `ir`
			- With the cursor inside the person's link, type `yar` (logseq-gardener): **y**ank **a**round **r**eference. `y` is Vim's copy, and `ar` is a text object that logseq-gardener adds for a link, the way Vim has `aw` for a word ([`:help text-objects`](https://vimhelp.org/motion.txt.html#text-objects)). LazyVim flashes `[[Person/Sam Rivera]]` to show what it copied ([LazyVim's autocmds](https://github.com/LazyVim/LazyVim/blob/main/lua/lazyvim/config/autocmds.lua)), and `p` (Vim) would paste it, as with any yank.
			- Type `yir`, **y**ank **i**nside **r**eference, to copy only `Person/Sam Rivera`, without the brackets. `ar` and `ir` work with every operator: `dar` deletes the whole link, and `cir` replaces the name inside the brackets.
		- ### 7. Copy a link for another block, and list what you can do with a link
			- Press `\yl` (logseq-gardener), **y**ank **l**ink, to copy the link under the cursor as a page link for another block, or for another program: `\yl` also puts it on the system clipboard ([`link.lua`](https://github.com/codekiln/logseq-gardener/blob/main/lua/lsg/link.lua#L141-L151)). On `[[Person/Sam Rivera]]` it copies the link as written, and a notification at the top right shows `Copied [[Person/Sam Rivera]]`. On a tag such as `#project`, it copies `[[project]]`, so the block you paste into links the page where `#project` would tag the block.
			- Press `\l` (logseq-gardener), for **l**ink. A menu titled with the link lists what you can do with it, each entry with the key that does it directly:
				- ```text
				  1. Open the page  gd
				  2. List its references  gr
				  3. Show its hover and hierarchy  K
				  4. Rename the page  <leader>cr
				  5. Copy its reference  \yl
				  ```
			- Press `Esc` to close the menu. I open `\l` when I've forgotten a key, read the key, and press the key itself the next time. Lesson 09, Tend the Garden, which isn't written yet, covers renaming a page.
		- ### 8. Save the journal and the new page
			- Type `:wall` (Vim) and press Enter to save both files at once, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]. At the bottom of the screen, Neovim shows the last file it saved, the person's new page:
				- ```text
				  "~/path/to/your-graph/pages/Person___Sam Rivera.md" [New] 1L, 27B
				  ```
			- The counts are for the practice graph's block, `- Works with me on [[lsg]]`, so yours differ with your project's name. The page is a Markdown file in your graph's `pages/` folder, named for the page with `___` in place of each `/`. Logseq reads the same file when it opens your graph.
			- Keep these blocks and the page; they're ordinary parts of your graph now. In the practice graph, or if you'd rather not keep them, press `dd` (Vim) on each of the two new blocks' lines and the page's file with `rm "pages/Person___Sam Rivera.md"` in your shell.
	- ## What You've Learned
		- You can now link a day's thought to the project and the people it involves, so their pages gather every day that mentions them. `[[` opens a menu of your graph's pages, and typing a name a part at a time narrows it from a namespace to one page. Linking a name no page has starts a new page, and `gd` and `:wall` give it a file. `]r` and `[r` step between links, `yar` and `yir` copy a link or the name inside it, `\yl` copies a link to paste in another block, and `\l` lists what else you can do with a link.
		- Press `Ctrl-w l` (Vim) to move to this lesson's window. Answer from memory, then press `za` (Vim) on an `Answer` to check, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. `za` changes this page, so run `:edit!` (Vim) when you've checked them.
			- You've typed `[[` and part of a page's name. What does the menu list, and how do you narrow it to the pages under one namespace?
				- Answer
				  collapsed:: true
					- The pages of your graph whose names match what you typed. Type the namespace and a `/`, such as `[[lsg/`, then the start of the next part.
			- How do you make a page for someone new?
				- Answer
				  collapsed:: true
					- Link their name, such as `[[Person/Sam Rivera]]`. The page exists once a block links it; `gd` opens it, and `:wall` saves its file after you write in it.
			- Which keymaps move the cursor to the next and the previous link?
				- Answer
				  collapsed:: true
					- `]r` and `[r` (logseq-gardener), for next and previous **r**eference.
			- How do you copy the whole link under the cursor, and how only the name inside its brackets?
				- Answer
				  collapsed:: true
					- `yar`, **y**ank **a**round **r**eference, and `yir`, **y**ank **i**nside **r**eference.
			- You've forgotten the key for something you want to do with a link. What do you press?
				- Answer
				  collapsed:: true
					- `\l` (logseq-gardener), which lists what you can do with the link under the cursor and the key for each.
		- Next is lesson 07, Tag and Reference Blocks, which isn't written yet. [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] lists the lessons as they're written.
