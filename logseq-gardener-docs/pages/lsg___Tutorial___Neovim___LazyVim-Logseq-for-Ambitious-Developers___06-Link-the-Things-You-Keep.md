tags:: [[Diataxis/Tutorial]]
alias:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-Link-a-Page-Follow-It-and-Come-Back]], [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-a-Page-Follow-It-and-Come-Back]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Link the Things You Keep
	- ## Introduction
		- A thought you wrote on one day is hard to find a month later, unless it links to the project or the person it's about.
		- You'll write a block in today's [[lsg/Journal]] that links a project you keep and a person you work with, a block nested under it that links a page you picked by typing its name one part at a time, and a new page for the person, saved as its own file. Logseq starts a page the moment you link its name ([Logseq's documentation on creating pages](https://docs.logseq.com/#/page/how%20to%20create%20pages%20in%20logseq)).
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] is done, and it ended with today's journal in the left window and this lesson in the right one.
	- ## Learning Goals
		- You'll link a day's thought to the project and the person it's about, so that from the project's page or the person's page you can find every day that mentions them.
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
				  - Write the next thought in the Journals view
				  ```
			- If today's journal has other blocks too, that's fine: this lesson adds its blocks at the end.
			- If your screen shows something else, quit with `:qa` (Vim) and open the two windows again:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
				- In Neovim, run `:vertical Lsg tutorial 06` (logseq-gardener), then `:setlocal winfixbuf` (Neovim), then press `Ctrl-w h` (Vim) and [`\jj`]([[lsg/Keymap/Backslash-jj]]) (logseq-gardener) to open today's journal.
		- ### 1. Link a project you keep
			- Think of a project you keep a page for in your graph, such as a piece of work or a house repair. If you're working in the practice graph, the copy of this documentation graph that [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] offers in its Prerequisites, use [[lsg]], the page for logseq-gardener itself.
			- Press `G` (Vim) to go to the last line of the journal, then [`o`]([[lsg/Keymap/o]]) (logseq-gardener) to start a new block below it. When the new bullet is indented, press [`Shift-Tab`]([[lsg/Keymap/Shift-Tab]]) (logseq-gardener) until it reaches the left edge, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]].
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
			- I link the project because of what it gives me later: [`gr`]([[lsg/Keymap/gr]]) on the project's page lists every block that links it, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]], so a year from now the project's page still leads me back to this day.
		- ### 2. Link a person who has no page yet
			- Think of someone you work with on that project who has no page in your graph yet. Still in Insert mode, type ` with [[Person/` and their name. The practice graph uses a person called Sam Rivera, as `Person/Sam-Rivera`:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  ```
			- While you type `Person/`, the completion menu may list pages whose names contain the letters of `Person` with other letters between them; in the practice graph, these are this book's lesson pages. When your graph already has a page under `Person/`, it comes first. By the time you've typed a name no page has, the completion menu shows no entries.
			- That's how Logseq makes a page: you link to a name, and the name becomes a page ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)). The `Person/` in front puts the page in the `Person` [[lsg/Namespace]], so all the people you keep sort together, and [`\h`]([[lsg/Keymap/Backslash-h]]) (logseq-gardener), for **h**ierarchy, on the page `Person` lists them, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]]. `\` is LazyVim's [[lsg/Local-Leader]], which starts logseq-gardener's keymaps. If your graph already keeps people under another name, such as `People/`, use that one.
			- Press `Esc` to go back to Normal mode. Keep this link; you'll open the person's page in step 4.
		- ### 3. Complete a page name part by part
			- In a big graph, many pages share the start of their names, and you can pick one by typing its name a part at a time, from the namespace down. Choose a namespace in your graph with several pages under it, such as the one you keep projects in, and a page under it you want to read next. In the practice graph, use [[lsg/How-To/Install-with-mise]], under [[lsg/How-To]].
			- Press `A` (Vim) to go back to the end of the line in Insert mode, press Enter to start a new block, and press [`Tab`]([[lsg/Keymap/Tab]]) (logseq-gardener) to nest it under the line with the two links. Type `Read [[`, the namespace's name and a `/`, such as `Read [[lsg/`. The completion menu lists the namespace's page and the pages under it. In the practice graph:
				- ```text
				  │ - Read [[lsg/]]
				              lsg
				              lsg/Ref
				              lsg/Block
				              lsg/Graph
				  ```
			- Type the start of the next part of the name, such as `How`. The menu narrows to the pages whose names match. In the practice graph, it narrows to [[lsg/How-To]] and the pages under it. On the right of [[lsg/How-To]], the menu shows the word namespace, because other pages sit under it:
				- ```text
				  │ - Read [[lsg/How]]
				                    lsg/How-To                    namespace
				                    lsg/How-To/Run-a-Release
				                    lsg/How-To/Use-the-Rust-SDK
				  ```
			- Finish that part, type a `/`, and type the start of your page's name, such as `-To/Ins`. In the practice graph, the menu narrows to the pages under [[lsg/How-To]] that match, with the install pages first and [[lsg/How-To/Install-with-mise]] at the top:
				- ```text
				  │ - Read [[lsg/How-To/Ins]]
				                           lsg/How-To/Install-with-mise
				                           lsg/How-To/Install-a-Release-Archive
				  ```
			- Press Enter to pick your page, type ` first`, and press `Esc`. In the practice graph, your journal now ends with:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  │ - Read [[lsg/How-To/Install-with-mise]] first
				  ```
		- ### 4. Start the person's page
			- Put the cursor inside the person's link: press `k` (Vim) to go up to the line with the two links, then `$` (Vim) to go to its end and `F/` (Vim) to go back to the `/` after `Person`:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				                                                ^
				  ```
			- Press [`K`]([[lsg/Keymap/Shift-k]]), as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. A window opens under the cursor:
				- ```text
				  Person/Sam-Rivera

				  This page has no file. Go to definition opens pages/Person___Sam-Rivera.md.

				  1 reference
				  ```
			- The `1 reference` is the link in your journal: the page exists because a block links it, and it gets a file once you write in it. Press `Esc` to close the window `K` opened, then [`gd`]([[lsg/Keymap/gd]]), as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. The left window now shows the person's new page with one empty bullet, and the tab bar shows `Person___Sam-Rivera.md`: each `/` of the page's name becomes `___` in its file name, as it did in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]].
			- Press `A` and type `Works with me on [[` and your project's name, and pick your project as in step 1. In the practice graph, the menu lists [[lsg]] first, so press Enter. blink.cmp can move up a page you picked recently, such as [[lsg/How-To/Install-with-mise]] in step 3; when your project isn't the first entry, press `Ctrl-n` until it is selected, then Enter. Now the project's page has two blocks that link it: one in today's journal and one on the person's page.
			- Press `Esc` to go back to Normal mode, then [`Ctrl-o`]([[lsg/Keymap/Ctrl-o]]) to come back to the journal, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. The cursor is back inside the person's link.
		- ### 5. Step from link to link
			- Press `0` to go to the start of the line, then `]r` (logseq-gardener), for next **r**eference: Logseq calls a link to a page a page reference ([Logseq's `en.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/dicts/en.edn#L115)). The cursor jumps to `[[lsg]]` and selects all of it, and the bottom left shows `VISUAL`. Press `]r` again, and the selection moves to the person's link; once more, and it moves to `[[lsg/How-To/Install-with-mise]]` on the next line. Press `[r` (logseq-gardener) to go back one link, to the person's.
			- `]` and `[` are LazyVim's keys for next and previous, as `]b` and `[b` go to the next and previous buffer ([LazyVim's keymaps](https://www.lazyvim.org/keymaps#general)). Past the last link, `]r` goes round to the first, as `n` does after a search ([`:help 'wrapscan'`](https://vimhelp.org/options.txt.html#%27wrapscan%27)).
			- The selection is ready for an operator, so `y` would copy the link. Press `Esc` to go back to Normal mode with the cursor on the person's link. I use `]r` most on a long block, where aiming the cursor at a link takes longer than stepping to it.
		- ### 6. Copy a link with `ar` and `ir`
			- With the cursor inside the person's link, type `yar` (logseq-gardener): **y**ank **a**round **r**eference. `y` is Vim's copy, and `ar` is a text object that logseq-gardener adds for a link, the way Vim has `aw` for a word ([`:help text-objects`](https://vimhelp.org/motion.txt.html#text-objects)). LazyVim flashes `[[Person/Sam-Rivera]]` to show what it copied ([LazyVim's autocmds](https://github.com/LazyVim/LazyVim/blob/main/lua/lazyvim/config/autocmds.lua)), and `p` (Vim) would paste it, as with any yank.
			- Type `yir`, **y**ank **i**nside **r**eference, to copy only `Person/Sam-Rivera`, without the brackets. `ar` and `ir` work with every operator: `dar` deletes the whole link, and `cir` replaces the name inside the brackets.
		- ### 7. Copy a link for another block, and list what you can do with a link
			- Press `\yl` (logseq-gardener), **y**ank **l**ink, to copy the link under the cursor as `[[page]]`, a page link you can paste into another block ([`link.lua`](https://github.com/codekiln/logseq-gardener/blob/main/lua/lsg/link.lua#L141-L151)). On `[[Person/Sam-Rivera]]` it copies what `yar` copied, and a notification at the top right shows `Copied [[Person/Sam-Rivera]]`. On a tag such as `#project`, `yar` copies `#project`, and `\yl` copies `[[project]]`, a link to the same page.
			- Press `\l` (logseq-gardener), for **l**ink. A menu titled with the link lists what you can do with it, each entry with the keymap that does it directly:
				- ```text
				  1. Open the page  gd
				  2. List its references  gr
				  3. Show its hover and hierarchy  K
				  4. Rename the page  <leader>cr
				  5. Copy its reference  \yl
				  ```
			- Press `Esc` to close the menu. I open `\l` when I've forgotten a keymap, read it in the menu, and press the keymap itself the next time. [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/10-Tend-the-Garden]] covers renaming a page.
			- `\l` does something else in Visual mode: it makes the selected text a link to a web page, as `Ctrl-l`, or `Cmd-l` on macOS, does in Logseq ([Logseq's `config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L340-L341), [`link.lua`](https://github.com/codekiln/logseq-gardener/blob/main/lua/lsg/link.lua)). You won't need one in this lesson, but I use it whenever a block names an article I read. Select the words with `v` (Vim) and press `\l`: they become `[the words]()`, and Neovim switches to Insert mode between the parentheses, so paste or type the URL and press `Esc`. A selected URL goes the other way: it becomes `[](url)`, and you type the label between the brackets. In Normal mode, `:Lsg link` writes an empty `[]()`.
			- When the URL is already on your clipboard, you can skip `\l`: select the words with `v` and press [`p`]([[lsg/Keymap/p]]) (Vim), or [`P`]([[lsg/Keymap/Shift-p]]) (that's `Shift+p`, Vim), and logseq-gardener writes `[the words](url)` instead of replacing the words, with the cursor on its closing `)` in Normal mode, as pasting over selected text does in Logseq ([Logseq's `paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L137-L146), [`link.lua`](https://github.com/codekiln/logseq-gardener/blob/main/lua/lsg/link.lua)). Your terminal's paste, `Cmd-v` on macOS, does the same. It works the other way round too: select a URL and put text over it, and the text becomes the label. Any other put replaces the selection, as Vim's `p` and `P` do ([`:help v_p`](https://vimhelp.org/change.txt.html#v_p)). This is the way I link an article: copy its URL in the browser, select its title in the block, and press `p`.
			- I paste a video or a tweet on its own, with nothing selected. In Normal mode, press `p` (Vim) with a YouTube URL on the clipboard, and logseq-gardener writes `{{video https://www.youtube.com/watch?v=…}}` in place of the bare URL. With a Twitter or X URL it writes `{{twitter https://x.com/…}}`. Logseq then plays the video or shows the tweet in the block, as it does when you paste the URL there ([Logseq's `paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L49-L57), [`paste_macro.lua`](https://github.com/codekiln/logseq-gardener/blob/main/lua/lsg/paste_macro.lua)). Neovim shows the text of the embed. Your terminal's paste does the same in Normal and Insert mode, and any other URL goes in as it is.
		- ### 8. Save the journal and the new page
			- Type `:wall` (Vim) and press Enter to save both files at once, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]. At the bottom of the screen, Neovim shows the last file it saved, the person's new page:
				- ```text
				  "~/path/to/your-graph/pages/Person___Sam-Rivera.md" [New] 1L, 27B
				  ```
			- The person's page is now a Markdown file in your graph's `pages/` folder, and Logseq reads the same file when it opens your graph, as [[lsg/Logseq-Markdown]] explains. `1L, 27B` is the size of the practice graph's page, its one line `- Works with me on [[lsg]]`; yours differs with your project's name.
			- Keep these blocks and the person's page. If you'd rather not keep them, press `dd` (Vim) on each of the two new blocks in the journal and `:w` (Vim) to save it, then delete the page's file in your shell with `rm pages/Person___Sam-Rivera.md`. In the practice graph, they go when you delete the copy, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] says.
	- ## What You've Learned
		- You can now link a day's thought to the project and the people it involves, and find that day again from their pages. `[[` opens a menu of your graph's pages, and typing a name a part at a time narrows it from a namespace to one page. Linking a name no page has starts a new page, and `gd` and `:wall` give it a file. `]r` and `[r` step between links, `yar` and `yir` copy a link or the name inside it, `\yl` copies a link to paste in another block, and `\l` lists what else you can do with a link, or in Visual mode turns the selection into a link to a web page. `p` or `P` over selected text with a URL on the clipboard makes that link in one step.
		- Press `Ctrl-w l` (Vim) to move to this lesson's window. Answer from memory, then press `za` (Vim) on a question to check, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], and [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] shows how to write and review cards in your own graph. `za` changes this page, so run `:edit!` (Vim) when you've checked them.
			- You've typed `[[` and part of a page's name. What does the menu list, and how do you narrow it to the pages under one namespace? #card
			  collapsed:: true
				- The pages of your graph whose names match what you typed. Type the namespace and a `/`, such as `[[lsg/`, then the start of the next part.
			- How do you make a page for someone new? #card
			  collapsed:: true
				- Link their name, such as `[[Person/Sam-Rivera]]`. The page exists once a block links it; `gd` opens it, and `:wall` saves its file after you write in it.
			- Which keymaps move the cursor to the next and the previous link? #card
			  collapsed:: true
				- `]r` and `[r` (logseq-gardener), for next and previous **r**eference.
			- How do you copy the whole link under the cursor, and how only the name inside its brackets? #card
			  collapsed:: true
				- `yar`, **y**ank **a**round **r**eference, and `yir`, **y**ank **i**nside **r**eference.
			- You've forgotten the keymap for something you want to do with a link. What do you press? #card
			  collapsed:: true
				- `\l` (logseq-gardener), which lists what you can do with the link under the cursor and the keymap for each.
		- Next you'll show the plan you wrote today on the person's page and the project's page, tag the person's page, and keep a screenshot with a block. In this lesson's window, run `:edit! %:h/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___07-Tag-and-Reference-Blocks.md` to open [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]] in this window, as at the end of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]].
