tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]], [[lsg/How-To/See-a-Page-Live-in-a-Browser]]

- # Tutorial: See and Edit a Page Live in a Browser
	- ## Introduction
		- Some of a garden reads better drawn than as text: how deep a block sits under the one above it, which tasks are checked off, and which words are links.
		- Logseq draws every block of a page except the one you are typing in ([Logseq's documentation on editing mode](https://docs.logseq.com/#/page/term%2Fediting%20mode)). You'll get much the same view of today's [[lsg/Journal]] in a browser beside Neovim, drawn as you type, before you save. Then you'll work from the browser's side: check a task off, change a block's text, nest a new block and follow a link, and each change goes into Neovim's buffer.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/10-Tend-the-Garden]] is done, and it ended with today's journal in the left window and this lesson in the right one.
		- A web browser. The browser opens on its own, in whichever browser your computer opens web pages in; put its window beside your terminal so you can see both.
	- ## Learning Goals
		- You'll see the page you're writing drawn much as Logseq draws it, as you type, so you can check how your blocks nest without saving or switching apps.
		- You'll check off a task, fix a block's text and add a block from the page as it's drawn, and pick up in Neovim where you clicked.
		- You'll keep the browser on one page while you work on another in Neovim.
	- ## Steps
		- ### Where you are
			- In Neovim, in your graph's folder, with today's journal in the left window and this lesson in the right one. Press `Ctrl-w h` (Vim) to move to the left window, in Normal mode: the bottom left of the screen shows `NORMAL`. If it shows `INSERT`, press `Esc`. The journal ends with the link to the cards' page and the deck you wrote in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/10-Tend-the-Garden]]:
				- ```text
				  - Keymaps to remember are on [[LazyVim/Keymaps]]
				  - {{cards [[LazyVim]]}}
				  │ - Summary: 2 items, 2 review counts [[2026-12-22]]
				  │ │ - Remembered:   1 (50%)
				  │ │ - Forgotten :   1 (50%)
				  ```
			- Any journal with a few blocks and a link works for this lesson, so if yours ends differently, carry on.
			- If your screen shows something else, quit with `:qa` (Vim) and open the two windows again:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
				- In Neovim, run `:vertical Lsg tutorial 11` (logseq-gardener), then `:setlocal winfixbuf` (Neovim), then press `Ctrl-w h` (Vim) and [`\jj`]([[lsg/Keymap/Backslash-jj]]) (logseq-gardener) to open today's journal.
		- ### 1. Open the live view
			- Press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) (logseq-gardener), for live **V**iew. That's `\`, then `V` (that's `Shift+v`). `\` is LazyVim's [[lsg/Local-Leader]], which starts logseq-gardener's keymaps. It's the capital of [`\v`]([[lsg/Keymap/Backslash-v]]), the preview from [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]], which shows the page as it's saved.
			- Your browser opens a new tab with today's journal, titled with the day's date, such as `2026-12-31 Thu`. Each block has its bullet, a link shows its page name in colour with the brackets dimmed, and a heading is drawn large. The block the cursor is in has a lighter background than the rest of the page: that's how the view marks where you are in Neovim. On a large graph, the tab may stay blank for a few seconds the first time, while logseq-gardener reads the graph.
			- `:Lsg live` (logseq-gardener) does what `\V` does.
		- ### 2. Type in Neovim and watch the browser
			- Press `G` (Vim) to go to the last line, and [`o`]([[lsg/Keymap/o]]) (logseq-gardener) to start a new block below it, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]. When the new bullet is indented, press [`Shift-Tab`]([[lsg/Keymap/Shift-Tab]]) (logseq-gardener) until it reaches the left edge. Type `Watch this block appear in the browser`, and look at the browser as you type: the block shows up at the end of the journal, with the light background, a moment after each key.
			- Press `Esc`, then `o` again, and type `LATER Check this task off in the browser`. If your graph uses `TODO` for a new task, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]] explains, type `TODO` in place of `LATER`. Press `Esc` to go back to Normal mode. In the browser, the block has a checkbox in front of it, with `LATER` in small capitals after the box:
				- ```text
				  - Watch this block appear in the browser
				  - LATER Check this task off in the browser
				  ```
			- You haven't saved: in the tab bar, the dot after the journal's file name, such as `2026_12_31.md`, marks changes that aren't saved yet. [`\v`]([[lsg/Keymap/Backslash-v]]) would show neither block, because it shows the file. The live view shows the buffer, which is why I keep it open while I write and use `\v` only to see what's saved.
		- ### 3. Check off a task in the browser
			- In the browser, click the checkbox in front of `LATER Check this task off in the browser`. The box fills with a tick, and in Neovim the line becomes `- DONE Check this task off in the browser`, with a message at the top right that says `Workspace edit Mark as DONE`. That's the same change [`\d`]([[lsg/Keymap/Backslash-d]]) makes, from [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]].
			- The change went into Neovim's buffer and isn't saved, like a change you'd typed in Neovim yourself.
		- ### 4. Change a block's text in the browser
			- In the browser, click the words `Watch this block appear in the browser`, away from any link. A box opens around the block, holding its text as it is in the file, with the cursor where you clicked. In Neovim, the cursor moves to the start of the same block's text, so when you find a block by reading the drawn page, you can go on writing there in Neovim. Clicking a block opens it for editing in Logseq too ([Logseq's documentation on editing mode](https://docs.logseq.com/#/page/term%2Fediting%20mode)).
			- Press `End` (`Cmd+Right` on a Mac) to go to the end of the text in the box, type `, then edit it there`, and press `Esc`. The box closes, and in Neovim the line reads:
				- ```text
				  - Watch this block appear in the browser, then edit it there
				  ```
			- In Neovim, press `u` (Vim). The text you typed in the browser goes away, as if you had typed it in Neovim. Press `Ctrl-r` (Vim) to bring it back.
			- In the browser, press `Cmd+z` (`Ctrl+z` on Linux and Windows). The text goes away again, in the browser and in Neovim, because the browser asks Neovim to undo, as if you had pressed `u` there. Press `Cmd+Shift+z` (`Ctrl+y` on Linux and Windows) to bring it back. These are Logseq's undo and redo keys ([Logseq's shortcuts](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L334-L338)). Neovim and the browser share one history, so either side undoes what the other did. The keys work with the box open too, as in Logseq: the browser keeps what you typed in the box, closes it, and then undoes.
		- ### 5. Nest a new block from the browser
			- Click `Watch this block appear in the browser, then edit it there` again, press `End` (`Cmd+Right` on a Mac), and press `Enter`. The box moves to a new, empty block under it, as Enter starts a new block in Logseq. Type `Nest this block from the browser` and press `Tab`: the block moves in under the one above it, as [`Tab`]([[lsg/Keymap/Tab]]) (logseq-gardener) nests a block in Neovim. Press `Up`, and the box moves to the block above, as the arrow keys walk from block to block in Logseq; `Down` brings it back. Press `Esc`. In Neovim:
				- ```text
				  - Watch this block appear in the browser, then edit it there
				  │ - Nest this block from the browser
				  - DONE Check this task off in the browser
				  ```
			- Logseq lists page names to pick from when you type `[[` in a block ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L651-L655)), and the browser's box does the same. Click `Nest this block from the browser`, press `End` (`Cmd+Right` on a Mac), and type ` see [[Lazy`. A list opens under the cursor with the page names that Neovim's menu from [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]] offers, in the same order. `Down` and `Up` move in the list, as in Logseq's, and `Enter` writes the link with its closing `]]` and leaves the cursor after it. `#` lists tags the same way. `Esc` closes the list and leaves the box open; press `Esc` again to leave the block, and the link goes into Neovim's buffer.
			- Logseq opens a menu of commands when you type `/` in a block ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L34-L103)), and the browser's box does the same. Click `Nest this block from the browser` again, press `End` (`Cmd+Right` on a Mac), type ` /todo` and press `Enter`. The box now starts with `TODO`, as `/todo` writes it in Neovim, and the cursor is back at the end of the text. The box lists the same commands as Neovim's `/` menu, in the same order.
			- Type ` /link` and press `Enter`. The box ends with `[]()`, with the cursor between `(` and `)`. Type `https://lazyvim.org` and press `Tab`: the cursor moves between `[` and `]`, as `Tab` moves it in Neovim. Type `LazyVim` and press `Tab` again, and the cursor goes past the link, which reads `[LazyVim](https://lazyvim.org)`. Press `Esc` to leave the block. [[lsg/How-To/See-a-Page-Live-in-a-Browser]] has the other commands, such as `<quote` and templates.
			- Logseq searches your blocks when you type `((` ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L657-L658)), and the browser's box does the same. Click `Nest this block from the browser` again, press `End` (`Cmd+Right` on a Mac), and type ` see ((check this task`. A list opens under the cursor with the blocks that Neovim's menu from [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]] offers, and a panel beside it shows the whole block that is selected. Press `Enter` on `DONE Check this task off in the browser`, and the box ends with `((`, the task's new id and `))`. Press `Esc` to leave the block. In Neovim, the block you typed in holds the reference, and the task gains an `id::` line, as Logseq gives a block an `id::` when you reference it ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1944-L1966)). The browser says `This change shows after you save the page` until you save the page with `:w`, and then the reference shows the task's text.
			- In the browser, the block you last left with `Esc` stays selected, with a light background, as Logseq selects a block you leave with `Esc`. Press `Shift+Up`: `Watch this block appear in the browser, then edit it there` joins the selection, and `Shift+Down` would add the block below instead. Press `Backspace`. Both blocks go, in one change, and the box opens at the end of the block above them, if your journal has one, as in Logseq. `Delete` does the same. These are Logseq's keys for a selection ([Logseq's shortcuts](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L301-L308)), and `Shift+click` on a block selects every block from the selection to it. Press `Esc` until no block has the light background: once to leave the box and once more to clear the selection. Then press `Cmd+z` (`Ctrl+z` on Linux and Windows): both blocks come back, because one change is one step in Neovim's undo.
		- ### 6. Follow a link from the browser
			- In the browser, scroll up to the block `Keymaps to remember are on [[LazyVim/Keymaps]]` and click `LazyVim/Keymaps`. If your journal doesn't have that block, click any link in it. The browser shows the page the link names, and Neovim opens the same page in the left window, as [`gd`]([[lsg/Keymap/gd]]) would. The page in the browser comes from Neovim's buffer, so you can edit it from either side.
			- In Neovim, press [`Ctrl-o`]([[lsg/Keymap/Ctrl-o]]) (Vim) to go back to the journal, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. The browser comes back to the journal too, with the light background on the block the cursor is in. The browser goes to any page you open in Neovim, by a link, a picker or `Ctrl-o`, so you press `\V` once each time you start Neovim.
		- ### 7. Keep the browser on one page
			- Sometimes I want the drawn page to stay put, such as a project page I'm reading while I write about it in my journal. Press [`<Space>uV`]([[lsg/Keymap/Space-u-Shift-v]]) (logseq-gardener). That's `Space`, then `u`, then `V` (that's `Shift+v`). A notification at the top right says `Disabled Live View Follows Neovim`, and in the browser the light background leaves the block it marked: with following off, the view no longer shows where you are in Neovim.
			- `<Space>u` is LazyVim's group of switches for what the screen shows ([LazyVim's keymaps](https://www.lazyvim.org/keymaps)), as with [`<Space>uX`]([[lsg/Keymap/Space-u-Shift-x]]) in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]]. **V** is the same letter as in `\V`, the live **V**iew.
			- Press `gg` (Vim) to go to the top of the journal. The browser doesn't move, and no block has the light background. While following is off, a link or a block you click in the browser doesn't move Neovim either.
			- Press `<Space>uV` again. The notification says `Enabled Live View Follows Neovim`, and the light background moves to the journal's first block, where the cursor is.
		- ### 8. Keep the blocks or let them go
			- The live view changed only Neovim's buffer, so the blocks are saved only if you save them. To keep them, run `:w` (Vim). They were practice, so I drop mine: run `:edit!` (Vim), which reloads the journal from its file and throws away the changes since your last save.
			- Leave the browser tab open if you like. It keeps showing the page you're on in Neovim for as long as Neovim runs.
	- ## What You've Learned
		- You can now see the page you're writing drawn much as Logseq draws it, in a browser beside Neovim. [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) opens it, and it redraws as you type, before you save, marking the block the cursor is in. In the browser, a click on a checkbox marks a task `DONE`, a click on a block's text opens it for editing and moves Neovim's cursor there, Enter and Tab add and nest blocks, and `Esc` and `Shift+Up` or `Shift+Down` select blocks. With blocks selected, `Tab` indents them, `Cmd+Shift+Up` and `Cmd+Shift+Down` (`Alt+Shift+Up` and `Alt+Shift+Down` on Linux and Windows) move them, `Cmd+c` (`Ctrl+c`) copies them and `Backspace` deletes them. Each change goes into Neovim's buffer, unsaved, where `u` in Neovim or `Cmd+z` in the browser undoes it. A link you click in the browser opens its page in Neovim, and the browser follows each page you open in Neovim, until [`<Space>uV`]([[lsg/Keymap/Space-u-Shift-v]]) turns following off.
		- Press `Ctrl-w l` (Vim) to move to this lesson's window. Answer from memory, then press `za` (Vim) on a question to check, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]. `za` changes this page, so run `:edit!` (Vim) when you've checked them.
			- How do you see the page you're writing in a browser, drawn much as Logseq draws it, as you type? #card
			  collapsed:: true
				- Press `\V` (logseq-gardener), for live **V**iew, the capital of `\v`. `:Lsg live` does the same.
			- What's the difference between `\v` and `\V`? #card
			  collapsed:: true
				- `\v` shows the page as it's saved in its file. `\V` shows Neovim's buffer, and redraws as you type, before you save.
			- What happens in Neovim when you click a block's text in the live view, change it and press `Esc`? #card
			  collapsed:: true
				- Neovim's cursor moves to the start of the block's text when you click, and the new text goes into Neovim's buffer when you press `Esc`, unsaved. `u` in Neovim undoes it.
			- How do you keep the live view on one page while you move around in Neovim? #card
			  collapsed:: true
				- Press `<Space>uV` (logseq-gardener) to turn following off, **V** as in `\V`, and press it again to turn following back on.
		- This is the last lesson of the book. Keep [[lsg/Ref/Neovim-Cheat-Sheet]] open beside Neovim while you're still learning the keymaps, and review the book's deck with `\f` when its cards come due. [[lsg/How-To/See-a-Page-Live-in-a-Browser]] has the rest of what the live view does, such as pasting a copied outline or a list from a web page as blocks, moving a block with `Cmd+Shift+Up` (`Alt+Shift+Up` off macOS) and styling the view with your graph's `custom.css`. [[lsg/Ref/Logseq-Desktop-in-Neovim]] lists what else Logseq's app does and how to do each thing in Neovim.
