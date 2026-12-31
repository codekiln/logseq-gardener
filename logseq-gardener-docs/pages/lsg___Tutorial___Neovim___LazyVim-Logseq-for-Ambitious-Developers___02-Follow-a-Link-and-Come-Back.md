tags:: [[Diataxis/Tutorial]]
alias:: [[lsg/Tutorial/Neovim/Follow-Links-Between-Pages]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Follow a Link and Come Back
	- ## Introduction
		- In a knowledge garden you read by following links from one page to the next, so you need a sure way back to where you started.
		- You'll leave this page by its links, the way you'd click through a [[lsg/Graph]] in Logseq ([Logseq's documentation on page and block references](https://docs.logseq.com/#/page/page%20and%20block%20references)), and come back to the line you left each time.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] is done, and its last step opened this page in Neovim.
	- ## Learning Goals
		- You'll read the start of a linked page from where you are, and decide whether to open it.
		- You'll follow links as far as you like, through text, page properties and an embedded [[lsg/Block]], and always get back to the line you left.
		- You'll keep a linked page open beside the one you're reading, as Logseq's right sidebar does, so you can look something up while the page you're reading stays open, with the cursor where you left it.
		- You'll see a page drawn the way Logseq draws it, to check what a reader of your published garden will see.
	- ## Steps
		- ### Where you are
			- In Neovim, on this page, in Normal mode: the bottom left shows `NORMAL`. The tab bar shows `lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___02-Follow-a-Link-and-Come-Back.md`. That's where lesson 01 left you.
			- When you press `gd`, Neovim replaces this lesson with the page you follow. Read each step to its end before you press `gd`, so you know what to look at on the other page and which key brings you back here.
			- If you're reading this in a browser, open [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] and follow its last step, Open the next lesson in Neovim. Then carry on from here in Neovim.
		- ### 1. Peek at a page without leaving
			- This sentence ends with a link to the page that shows how to install `lsg` using mise: [[lsg/How-To/Install-with-mise]]
			- Type `/with-mise` and press Enter. The cursor lands inside that link. Press `n` if it lands anywhere else in the page first.
			- Press `K`. A window opens beside the cursor with the page's title, how many places link to it and its first lines. Move the cursor and the window closes.
			- `K` comes from Vim, where it looks up the word under the cursor ([`:help K`](https://vimhelp.org/various.txt.html#K)). On a page of your graph, Neovim hands `K` to logseq-gardener ([`K-lsp-default`](https://neovim.io/doc/user/lsp.html#K-lsp-default)), which shows the page the link names. `K` has no mnemonic; I remember it as the key I press before I decide whether to go.
		- ### 2. Follow the link and come back
			- Put the cursor back inside [[lsg/How-To/Install-with-mise]] in step 1 and press `gd`, for **g**o to **d**efinition. In code, `gd` jumps to where a function is defined ([LazyVim's LSP keymaps](https://www.lazyvim.org/keymaps#lsp)); on a link, logseq-gardener opens the page the link names.
			- You're now on the install page, and the tab bar shows `lsg___How-To___Install-with-mise.md`. Each `/` of the page title is written `___` in the file name. Look at the heading at the top, which begins `# How To Install`, then press `Ctrl-o`.
			- `Ctrl-o` ([`:help CTRL-O`](https://vimhelp.org/motion.txt.html#CTRL-O)) takes you back to the link in step 1, because each `gd` adds a place to Vim's jump list, even when it opens another page. I think of it as **o**ut, back out of where I went.
			- Now click [[lsg/How-To/Install-with-mise]] in step 1 with the mouse. You land on the install page again: logseq-gardener opens a link you click as `gd` does, the way a click follows a link in Logseq. Press `Ctrl-o` to come back. A click has no key to remember. A click on plain text only moves the cursor, and a drag across a link selects text, so the mouse still puts the cursor where you want it.
		- ### 3. Follow a page named in a property
			- The first lines of this page are its properties. The `see-also::` line names [[lsg/Ref/Neovim-Cheat-Sheet]], a page that lists the keymaps in tables.
			- Press `gg`, type `/Cheat` and press Enter. The cursor lands inside `[[lsg/Ref/Neovim-Cheat-Sheet]]` on the `see-also::` line. Press `gd`. A page name in a property is a link like any other.
			- On the cheat sheet, find the heading `## Move between pages` and its first row, `Read a page or block in a hover window`, which is `K` from step 1. Then press `Ctrl-o` to come back to the `see-also::` line.
			- Type `/Follow an embedded` and press Enter to reach step 4.
		- ### 4. Follow an embedded block
			- The line that starts `{{embed` embeds the block of the install page that holds the install command. Under it, Neovim shows that block and the code block nested under it, each line behind a heavy bar `┃`, the way Logseq shows an embedded block in its place. A line wider than the window is cut off at the window's right edge; you'll open the block with `gd` in a moment and read the whole line there.
				- {{embed ((23ecf0c0-bef8-45bf-8fa8-26a273de5901))}}
			- Put the cursor on the `{{embed` line and press `j`. The cursor skips the lines behind the bar and lands on the line that starts `Put the cursor on the {{embed line`, because those lines aren't in the file; logseq-gardener draws them so you can read the block where it's embedded. Press `k` to go back to the `{{embed` line.
			- Put the cursor on the id, `23ecf0c0-bef8-45bf-8fa8-26a273de5901`, and press `gd`. You land on the install page, on the block the id names, which starts `You can install` and holds the install command. Press `Ctrl-o` to come back to the embed.
		- ### 5. Go forward again
			- Press `Ctrl-i` ([`:help CTRL-I`](https://vimhelp.org/motion.txt.html#CTRL-I)). You're back on the install page's block: `Ctrl-i` goes forward along the jump list, the way `Ctrl-o` went back. Press `Ctrl-o` to return to the embed.
			- Here's the whole trip of steps 2 to 5:
				- ```text
				  this lesson ──gd─────▶ Install with mise   ──Ctrl-o──▶ this lesson
				  this lesson ──gd─────▶ Neovim Cheat Sheet  ──Ctrl-o──▶ this lesson
				  this lesson ──gd─────▶ the embedded block  ──Ctrl-o──▶ this lesson
				  this lesson ──Ctrl-i─▶ the embedded block  ──Ctrl-o──▶ this lesson
				  ```
			- `Ctrl-o` is the key I press most in a garden. I follow any link that looks interesting, because I know `Ctrl-o` brings me back.
		- ### 6. Read a linked page beside this one
			- In Logseq, a Shift-click on a link opens the page in the right sidebar, so you can read it next to the page you're on. In Neovim, a split to the right takes the sidebar's place.
			- Here is the cheat sheet you opened from `see-also::` in step 3, a page I like to keep open beside the one I'm reading: [[lsg/Ref/Neovim-Cheat-Sheet]]
			- Type `/Sheet]` and press Enter. The cursor lands inside that link. Press `\s`. `\` is LazyVim's [[lsg/Local-Leader]], which starts logseq-gardener's keymaps. The window splits in two: the cheat sheet opens on the right with the cursor in it, and this lesson stays on the left. `s` is for Logseq's right **s**idebar, and for the **s**plit that takes its place. `:Lsg split` does the same.
			- On the right, under `## Move between pages`, find the row `Open the page or block in a split beside this one`, which is `\s`. Then press `Ctrl-w c` to close the split ([`:help CTRL-W_c`](https://vimhelp.org/windows.txt.html#CTRL-W_c)). I think of it as **c**lose. The cursor is back in this lesson, inside the link you left. `Ctrl-o` works in the split too, but it brings this lesson into the right-hand window, so you'd see it twice; I close the split instead.
			- logseq-gardener also opens the split when you Shift-click a link. Many terminals keep Shift-click for selecting text and never send it to Neovim; if your Shift-click selects text, your terminal kept the click. In Ghostty, add `mouse-shift-capture = true` to its config ([Ghostty's `mouse-shift-capture`](https://ghostty.org/docs/config/reference#mouse-shift-capture)). I press `\s`, because my hands are already on the keyboard when I find a link I want beside me.
		- ### 7. See this page as Logseq draws it
			- Logseq draws a page as you read it: bullets as dots, links in colour and an embedded block in full. Neovim draws the embed in step 4 that way too. The preview shows the whole page as the book's website draws it, the way a reader of your published garden sees it.
			- With the cursor anywhere on this page, press `\v` (logseq-gardener), for **v**iew. `:Lsg preview` does the same. The first time, logseq-gardener starts `lsg preview` for this graph, which takes a few seconds; then your browser opens a tab with this lesson, drawn the way the book's website draws it.
			- In the browser, find step 4. In place of the `{{embed` line, the browser shows the block you read behind the bar in Neovim, starting `You can install` and ending with the install command in a code block, with each line wrapped to fit.
			- Click the cheat sheet's link in step 6 in the browser. The browser shows the cheat sheet, drawn the same way: a link in the preview opens the page it names. Press the browser's Back button to return to this lesson, then switch back to your terminal. Neovim still shows this lesson, with the cursor where you pressed `\v`.
			- The preview draws the file as saved on disk, so in your own graph you save with `:w` before you press `\v`, and the browser tab reloads itself each time you save. I press `\v` before I publish a page, to read it once the way a reader of my published garden will.
			- If no tab opens and Neovim shows a message that starts `Lsg preview:`, press `<Space>snl` to read the whole message, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim]] shows. [[lsg/How-To/Preview-a-Page-in-a-Browser]] has more on the preview.
	- ## What You've Learned
		- You can move through a garden by its links: `K` shows the start of a linked page, `gd` opens the page or block that a link, a property or an embed names, `Ctrl-o` and `Ctrl-i` take you back and forward through the places you jumped to, `\s` opens a linked page in a split beside yours, and `\v` shows the page in your browser the way Logseq draws it.
		- Answer from memory, then open the answer to check. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], and [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] shows how to write and review cards in your own graph.
			- Which key shows a linked page without leaving yours? #card
			  collapsed:: true
				- `K`, the key Vim uses to look up the word under the cursor; in a graph it shows the linked page.
			- Where does `gd` take you from a page name in `see-also::`? #card
			  collapsed:: true
				- To that page, as from any link.
			- How do you get back to the line you followed a link from? #card
			  collapsed:: true
				- `Ctrl-o`, back along Vim's jump list; `Ctrl-i` goes forward again.
			- Which keymap opens a linked page in a split beside yours, as Logseq's right sidebar does, and which key closes the split? #card
			  collapsed:: true
				- `\s`, for **s**idebar and **s**plit, or `:Lsg split`; `Ctrl-w c` closes the split.
			- Which keymap opens the page you're on in your browser, drawn the way Logseq draws it? #card
			  collapsed:: true
				- `\v`, for **v**iew, or `:Lsg preview`. The browser shows the file as saved, so save with `:w` first.
		- Before you go on, try it on your own: follow links outward from this page for a while, and get back here using only `Ctrl-o`.
		- Next, in the Navigate part, you'll see which pages link to the one you're on: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]]. Put the cursor inside that link and press `gd`, as in step 2.
