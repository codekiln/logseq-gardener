tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Tag and Reference Blocks
	- ## Introduction
		- The same thought often belongs on more than one page, and in Logseq you write it once and show it on each.
		- You'll take one block from today's [[lsg/Journal]], the one that plans the next step, and show it in two more places: as a reference in a sentence on the person's page ([Logseq's documentation on block references](https://docs.logseq.com/#/page/the%20basics%20of%20block%20references)), and as an embed at the end of the project's page ([Logseq's documentation on embeds and references](https://docs.logseq.com/#/page/the%20difference%20between%20block%20embeds%20and%20block%20references)). The person's page also gets a `tags::` property, and today's journal gets a block with a picture from your clipboard.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]] is done, and it ended with today's journal in the left window and this lesson in the right one.
	- ## Learning Goals
		- You'll write a plan once, in today's journal, and show it on the pages of the person and the project it's about. When you change the plan, both pages show the change.
		- You'll tag a page with the kind of thing it's about, so you can find all your people, or all your projects, from one page.
		- You'll keep a screenshot with the block it belongs to, in a file Logseq shows as a picture.
	- ## Steps
		- ### Where you are
			- In Neovim, in your graph's folder, with today's journal in the left window and this lesson in the right one. Press `Ctrl-w h` (Vim) to move to the left window, in Normal mode: the bottom left of the screen shows `NORMAL`. If it shows `INSERT`, press `Esc`. The journal ends with the blocks you wrote in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]], with your own project and person in place of the practice graph's:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  │ - Read [[lsg/How-To/Install-with-mise]] first
				  ```
			- If your screen shows something else, quit with `:qa` (Vim) and open the two windows again:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
				- In Neovim, run `:vertical Lsg tutorial 07` (logseq-gardener), then `:setlocal winfixbuf` (Neovim), then press `Ctrl-w h` (Vim) and [`\jj`]([[lsg/Keymap/Backslash-jj]]) (logseq-gardener) to open today's journal. If the journal no longer has the two blocks, write them again as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]].
		- ### 1. Copy a block's reference
			- Press `G` (Vim) to go to the last line of the journal, then `k` (Vim) to go up to the line `- Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]`.
			- Press `\yr` (logseq-gardener), for **y**ank **r**eference. `\` is LazyVim's [[lsg/Local-Leader]], which starts logseq-gardener's keymaps, and `y` is Vim's key for copying. A notification at the top right shows what `\yr` copied, a block reference such as `((6b2a05b3-c427-4233-9159-00c6e3ac4aae))`. Under it, a second one says `Workspace edit Write the block id`: Neovim shows that message when logseq-gardener changes a page for you ([`handlers.lua`](https://github.com/neovim/neovim/blob/v0.12.6/runtime/lua/vim/lsp/handlers.lua#L198-L200)). The change is a new line under the block:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  │ id:: 6b2a05b3-c427-4233-9159-00c6e3ac4aae
				  │ - Read [[lsg/How-To/Install-with-mise]] first
				  ```
			- A block reference is the block's id in double parentheses, and the `id::` line is where the block keeps that id. Logseq does the same when you copy a block reference in Logseq Desktop: it writes an `id::` property on the block if the block has none, and hides the line ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3156-L3174), [`id::`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L955-L973)). Neovim shows it. Leave the `id::` line in place: Logseq and logseq-gardener look up the block by that id, so a reference to the block stops working when the line is gone. Your id differs from `6b2a05b3-c427-4233-9159-00c6e3ac4aae`, because every block has its own.
			- `:Lsg ref` (logseq-gardener) does what `\yr` does.
		- ### 2. Reference the block on the person's page
			- Press `$` (Vim) to go to the end of the line, then `F/` (Vim) to go back to the `/` after `Person`, and [`gd`]([[lsg/Keymap/gd]]) to open the person's page, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]]. The page has the block you wrote there, `- Works with me on [[lsg]]`.
			- Press `G` to go to its last line and [`o`]([[lsg/Keymap/o]]) (logseq-gardener) to start a new block below it. You're in Insert mode. Type `Next step: `, then `Esc` and `p` (Vim) to put the reference you copied. After the reference, in grey, Neovim shows the block's first line:
				- ```text
				  - Works with me on [[lsg]]
				  - Next step: ((6b2a05b3-c427-4233-9159-00c6e3ac4aae)) Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  ```
			- Press `k` (Vim) to move up a line. The id disappears, and the block line reads as Logseq shows it, with the block's text where the reference is:
				- ```text
				  - Works with me on [[lsg]]
				  - Next step: Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  ```
			- Press `j` (Vim) to come back. The line the cursor is on shows the reference as written, so you can still change it. If you'd rather see every id, `<Space>uh` (LazyVim), for **u**I **h**ints, turns the grey text off, and each reference shows its id again.
			- The grey text isn't in the file: the file holds only the reference. Logseq draws the block's text in place of the reference ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L877-L885)), so when you change the plan in the journal, the person's page shows the new plan. That's why I reference a block instead of copying its text: I write the plan once, in the journal of the day I made it, and every page that references it stays up to date.
		- ### 3. Read the referenced block and go to it
			- The cursor is on the last `)` of the reference. Press [`K`]([[lsg/Keymap/Shift-k]]), as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. A window opens under the cursor. Its first line is the block's page, today's journal, written in your graph's date format. Under it are the block's text and how many places reference the block:
				- ```text
				  2026-12-22

				  Plan the next step for [lsg] with [Person/Sam-Rivera]

				  1 reference
				  ```
			- The plan has no blocks under it. When a block you reference does, `K` lists them under its text, one line each, as Logseq's preview does, and leaves out what a collapsed block hides.
			- Press `Esc` to close the window, then `gd`. The left window shows today's journal with the cursor on `- Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]`: `gd` on a block reference goes to the block. Press [`Ctrl-o`]([[lsg/Keymap/Ctrl-o]]) to come back to the person's page, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. The cursor is back on the reference.
			- Sometimes I want the words themselves and not a reference, such as when I quote a plan in a note I'll send. Logseq's `Ctrl-Shift-r` (`Cmd-Shift-r` on macOS) puts the block's text in place of the reference. Press `\rt` (logseq-gardener), for **r**eplace with **t**ext. The line now holds the plan's words in place of the reference:
				- ```text
				  - Next step: Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  ```
			- Press `u` (Vim) to undo, so the reference comes back and the person's page keeps following the plan. `\re` (logseq-gardener), for **r**eplace with **e**mbed, turns the reference into an embed instead, which step 5 explains. `:Lsg replace text` and `:Lsg replace embed` (logseq-gardener) do what `\rt` and `\re` do, and [`\l`]([[lsg/Keymap/Backslash-l]]) lists both with the other things you can do with the reference.
		- ### 4. Tag the person's page
			- A page's properties go at the top of its file, before its first block, as `key:: value` lines without a dash, as [[lsg/Logseq-Markdown]] explains. `tags::` is the property Logseq uses to say what kind of thing a page is about. When the person's page has the line `tags:: [[Person]]`, Logseq lists the person's page on the page Person, under "Pages tagged with" ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L228-L240)). I tag each person's page with Person, so the page Person lists everyone I work with.
			- Press `gg` (Vim) to go to the first line, then `O` (logseq-gardener) to start a new block above it. You're in Insert mode, on a line that starts with `- `.
			- Type `tags:: `. When you type the space after `::`, the `- ` goes away and the line reads `tags:: `: a property you type on a page's first block becomes a property of the whole page, as it does in Logseq ([`file/core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L34-L46)), and logseq-gardener writes it without the dash.
			- Type `[[Pers`. The completion menu lists the pages whose names match, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]], with Person first. If you tag people in your graph with another page, such as People, type that name instead. Press Enter to pick the page, then `Esc`. The page now starts:
				- ```text
				  tags:: [[Person]]
				  - Works with me on [[lsg]]
				  - Next step: ((6b2a05b3-c427-4233-9159-00c6e3ac4aae))
				  ```
			- Press `0` (Vim) and `fP` (Vim) to put the cursor on `Person`, then `gd` to open the page Person. Press [`gr`]([[lsg/Keymap/gr]]), as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]], to list the places that name Person: every `tags:: [[Person]]` line and every link to the page. In your own graph, the picker lists them. In the practice graph, the person's `tags::` line is the only place, and with one place to list, the picker goes straight to it ([snacks.nvim's `auto_confirm`](https://github.com/folke/snacks.nvim/blob/main/lua/snacks/picker/config/defaults.lua#L108)), so the left window shows the person's page again, with the cursor on `tags:: [[Person]]`. In your graph, pick the person's page in the picker to come back to it.
		- ### 5. Embed the block on the project's page
			- Press `\jj` to go back to today's journal, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]. The cursor is on `- Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]`, where you left it in step 3.
			- Press `\ye` (logseq-gardener), for **y**ank **e**mbed. The notification at the top right shows what it copied, an embed of the block, such as `{{embed ((6b2a05b3-c427-4233-9159-00c6e3ac4aae))}}`. The block already has its `id::` line, so `\ye` uses that id. `:Lsg embed` (logseq-gardener) does what `\ye` does.
			- Press `0` and [`]r`]([[lsg/Keymap/RightBracket-r]]) to select `[[lsg]]`, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]], then `Esc` and `gd` to open your project's page. Press `G` and `o` to start a new block after its last line, and press [`Shift-Tab`]([[lsg/Keymap/Shift-Tab]]) (logseq-gardener) until the new bullet reaches the left edge. Then press `Esc` and `p` to put the embed. On an empty block, logseq-gardener puts the text after the dash and a space, as typing does, so the block reads as a block in Logseq. The page ends with the embed, and Neovim draws the plan under it:
				- ```text
				  - {{embed ((6b2a05b3-c427-4233-9159-00c6e3ac4aae))}}
				    ┃ • Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				    ┃   • Read [[lsg/How-To/Install-with-mise]] first
				  ```
			- Logseq Desktop draws a reference as the block's text inside your sentence. It draws an embed as the whole block and the blocks nested under it ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L798-L814)), and logseq-gardener does the same under the embed's line. As in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]], the heavy bar `┃` marks the embed's lines; it is heavier than the thin indent guides LazyVim draws between bullets. I reference a plan when I mention it in a sentence, and I embed it on the project's page to see the plan and its next steps together.
			- The lines with the heavy bar aren't in the file, so `j` and `k` skip them, and you can't edit them where they show, as you can in Logseq. To change the plan, press `gd` on the embed to go to the block, as you would on a reference; `K` shows it too. When you add a next step under the plan, the embed shows it as soon as you type it.
			- [`<Space>uM`]([[lsg/Keymap/Space-u-Shift-m]]) (logseq-gardener) hides those lines and shows them again, leaving the plan's first line in grey after the embed. **M** is for **m**acro: Logseq writes an embed as the macro `{{embed}}`.
			- Press `\jj` to come back to today's journal. `Ctrl-o` would take two presses here, because `G` is a jump too ([`:help jump-motions`](https://vimhelp.org/motion.txt.html#jump-motions)).
		- ### 6. Paste a picture into a block
			- Logseq saves a picture you paste into a block in the graph's `assets/` folder and links it from the block ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1530-L1553)). In LazyVim, logseq-gardener reads the picture from the clipboard with a command-line tool, the one [img-clip.nvim](https://github.com/HakonHarnes/img-clip.nvim) uses: `pngpaste` on macOS, `wl-paste` on Wayland, `xclip` on X11 and PowerShell on Windows.
			- Take a screenshot of something that goes with your plan, such as a sketch or a page of notes, and copy it to the clipboard. On macOS, `Shift-Ctrl-Cmd-4` copies the part of the screen you select ([Apple's screenshot guide](https://support.apple.com/en-us/102646)).
			- Press `G` and `o` to start a new block after the last line of the journal, and press `Shift-Tab` until the new bullet reaches the left edge. Type `Sketch of the plan: ` and press `Esc` to go back to Normal mode.
			- Press `\i` (logseq-gardener), for **i**mage. logseq-gardener saves the picture in your graph's `assets/` folder, under a name made of `image_` and the time of the paste, and puts a link to it after the cursor, as `p` puts text:
				- ```text
				  - Sketch of the plan: ![image.png](../assets/image_1797916245513_0.png)
				  ```
			- Logseq Desktop names the file and writes the link the same way when you paste a picture into a block, so Logseq Desktop shows your picture in this block. `:Lsg image` (logseq-gardener) does what `\i` does.
			- Your picture now shows under the link, the way Logseq shows it in the block. [snacks.nvim's image module](https://github.com/folke/snacks.nvim/blob/main/docs/image.md) (LazyVim) draws the picture: LazyVim installs snacks.nvim but leaves the image module off, and logseq-gardener turns it on in your graph's pages and points the link at your graph's `assets/` folder. I see the picture in Ghostty, inside tmux. If you see only the link, your terminal can't draw pictures: run `:checkhealth lsg` (logseq-gardener) to find out why. kitty, Ghostty and WezTerm draw them, inside tmux too. Until then, `gx` (Neovim) on the link opens the picture in your system's image viewer.
			- A screenshot often shows larger than you want next to your notes. In Logseq Desktop you'd drag the picture's edge, and Logseq saves the size after the link ([`resize-image!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1836-L1844)). With the cursor on the link, press [`\-`]([[lsg/Keymap/Backslash-Minus]]) (logseq-gardener) to make the picture narrower, and [`\+`]([[lsg/Keymap/Backslash-Plus]]) (logseq-gardener) to make it wider again: the signs are Vim's own `Ctrl-w -` and `Ctrl-w +`, which resize windows. logseq-gardener writes the size after the link as Logseq does, such as `{:height 250, :width 500}`, so the picture has the same size in Logseq Desktop. [`\=`]([[lsg/Keymap/Backslash-Equals]]) (logseq-gardener) takes the size away.
			- If a warning at the top right says `No clipboard tool found`, install `pngpaste` on macOS, `wl-clipboard` on Wayland or `xclip` on X11, and press `\i` again. If it says `The clipboard holds no image.`, the clipboard still holds the embed you copied in step 5: take the screenshot again and press `\i`.
		- ### 7. Add a file of any kind
			- A file you're working from, such as a PDF you take notes on or a spreadsheet for the plan, is easiest to find again in the block that talks about it. Logseq's `/Upload an asset` command copies a file of any kind into the graph's `assets/` folder and links it from the block ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L236-L240)).
			- With the cursor on the line that starts `- Sketch of the plan:`, press `o` (logseq-gardener) to start a new block under it. Type `Notes for the plan: ` and press `Esc` to go back to Normal mode.
			- Press `\U` (logseq-gardener), that's `\` and then `Shift+u`, for **U**pload an asset, Logseq's name for the command. The command line at the bottom of the screen reads `:Lsg asset `. Type the path of a file that goes with your plan, such as `~/Downloads/` and the first letters of its name, press `Tab` to complete the name, and press Enter. logseq-gardener copies the file into `assets/`, under the name Logseq would give it, and puts a link to it after the cursor:
				- ```text
				  - Notes for the plan: [notes.docx](../assets/notes_1797916245513_0.docx)
				  ```
			- Look at the start of the link: it has no `!`. Logseq writes `!` only for a picture, a sound, a video or a PDF, which it shows in the block, and a plain link for any other file ([`assets.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/assets.cljs#L117-L128)). `gx` (Neovim) on the link opens the file in the app your system uses for it ([`:help gx`](https://neovim.io/doc/user/various.html#gx)).
			- If you read PDFs in Logseq Desktop and highlight them there, Logseq keeps each highlight as a block on a page named `hls__` and the PDF's name, such as `hls__paper_1797916245513_0` ([`pdf/assets.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L149-L204)). Press [`gx`]([[lsg/Keymap/gx]]) (Neovim, extended by logseq-gardener) on a highlight's text on that page, or on a `((reference))` to the highlight in your journal, and the PDF opens in your PDF reader at the highlight's page, as a click on the highlight does in Logseq ([`open-block-ref!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L220-L237)). You still make the highlight in Logseq Desktop, because Neovim can't show a PDF. If the PDF opens at its first page, a message at the top right says which page the highlight is on, and `pdf_reader` in [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] says how to name your reader's command.
			- In Logseq Desktop you can also drop a file on a block. Many terminals type a dropped file's path as a paste; [img-clip.nvim's table of terminals](https://github.com/HakonHarnes/img-clip.nvim/blob/99848daf801789dbebe2192b475eb887d375002c/README.md?plain=1#L388-L420) says which ones do on each system. In Normal mode, logseq-gardener adds a dropped file the way `\U` does; in Insert mode the path goes in as text.
			- If a warning at the top right says the path `is not a file`, check the path: press `\U` again and press `Tab` after each folder name to see what's in it.
		- ### 8. Save every page you changed
			- Type `:wall` (Vim) and press Enter, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]], to save every page you changed in this lesson: today's journal, the person's page and the project's page. The picture was saved when you pressed `\i`, and the file when you pressed Enter after `\U`.
			- Keep these blocks and pages. If you'd rather not keep them, delete the lines you added with `dd` (Vim) in each page, keep the `id::` line, and run `:wall`, then delete the picture and the file from your graph's `assets/` folder in your shell. In the practice graph, they go when you delete the copy, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] says.
	- ## What You've Learned
		- You can now write a thought once and show it in other places: `\yr` copies a reference to the block under the cursor, which shows the block's text in a sentence, and `\ye` copies an embed, which shows the whole block as a block of its own. Both give the block an `id::` line, which stays. `p` puts either one, `K` shows the block and `gd` goes to it, and `\rt` puts the block's words in place of a reference. You put a `tags::` line above a page's first block to say what kind of thing the page is about, and `gr` on the tag lists what's tagged with it. `\i` pastes a picture from the clipboard into `assets/` and links it, and `\U` does the same for any file on your computer.
		- Press `Ctrl-w l` (Vim) to move to this lesson's window. Answer from memory, then press `za` (Vim) on a question to check, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], and [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] shows how to write and review cards in your own graph. `za` changes this page, so run `:edit!` (Vim) when you've checked them.
			- Which keymap copies a reference to the block under the cursor, and which copies an embed of it? #card
			  collapsed:: true
				- `\yr`, **y**ank **r**eference, and `\ye`, **y**ank **e**mbed (logseq-gardener).
			- What does the block get the first time you copy its reference or embed, and why do you keep it? #card
			  collapsed:: true
				- An `id::` line under its first line. Logseq and logseq-gardener look up the block by that id, so every reference and embed of the block needs it.
			- When do you reference a block, and when do you embed it? #card
			  collapsed:: true
				- Reference it to show its text inside a sentence; embed it to show the whole block, with the blocks under it, as a block of its own.
			- Where does a `tags::` line for the whole page go? #card
			  collapsed:: true
				- At the top of the file, before the first block, with no dash.
			- How do you put a referenced block's words in place of the reference? #card
			  collapsed:: true
				- Put the cursor on the reference and press `\rt` (logseq-gardener), for **r**eplace with **t**ext.
			- How do you paste a screenshot from the clipboard into a block? #card
			  collapsed:: true
				- Press `\i` (logseq-gardener), for **i**mage, in Normal mode. It saves the picture in `assets/` and puts the link after the cursor.
			- How do you add a PDF or any other file from your computer to a block? #card
			  collapsed:: true
				- Press `\U` (logseq-gardener), for **U**pload an asset, type the file's path on the command line and press Enter. Dropping the file on the terminal in Normal mode does the same.
		- Next you'll turn a block of today's journal into a task, start it and finish it, give tasks a priority, and list the ones you haven't finished. In this lesson's window, run `:edit! %:h/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___08-Track-Tasks.md` to open [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]] in this window, as at the end of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]].
