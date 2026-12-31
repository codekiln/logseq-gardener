tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: See What Links Here
	- ## Introduction
		- At the heart of every knowledge garden is a rich set of links between pages. 
		- You'll start from a page and find other pages that link to it, the pages under it in a [[lsg/Namespace]]. Logseq shows these at the bottom of a page as Linked References, Unlinked References and Hierarchy. 
		- [Logseq's documentation on why linking matters](https://docs.logseq.com/#/page/why%20linking%20matters) shows Linked References and Unlinked References in the app.
		- When I come back to a page after a few weeks, the pages that mention it often tell me more than the page itself. This is how I find them.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]] is done, and its last step opened this page in Neovim.
	- ## Learning Goals
		- You'll see every place that links to the page you're reading, and open one of them, then come back to the line you were on.
		- You'll find where you wrote a page's name in plain text, often before the page existed, so you can turn each one into a link and see it under the page's Linked References.
		- You'll open a page under a [[lsg/Namespace]] when you remember the namespace but not the page's name.
		- You'll move from a page to the pages it links to, and to the pages that link to it, as Logseq's Page graph shows them.
		- You'll read each block that links to a page together with the blocks nested under it, as Logseq shows them below the page.
	- ## Steps
		- ### Where you are
			- In Neovim, on this page, in Normal mode: the bottom left shows `NORMAL`. The tab bar shows `lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___03-See-What-Links-Here.md`. You came here with [`gd`]([[lsg/Keymap/gd]]) from the end of lesson 02.
			- The steps use the example pages under [[Foods/Fruits]], one page each for an apple, a banana and a cherry.
		- ### 1. List what links to a page from its link
			- [[Foods/Fruits/Banana]] is the example page about bananas, and other pages link to it.
			- Type `/Banana]` and press Enter. The cursor lands inside the link to the banana page.
			- Press `gr`, for **g**o to **r**eferences. LazyVim maps `gr` to the references of the word under the cursor ([LazyVim's LSP keymaps](https://www.lazyvim.org/keymaps#lsp)), and on a link, logseq-gardener lists every place in the graph that links to the page the link names. A picker titled `Lsp References` opens, with one line for each of those places and a preview of the selected one beside the list. Each line starts with the name of the page it's on, as Logseq names pages, and the preview's title shows the page's file, in case you want it. The list also holds the first line of the banana page itself, because `gd` on the link goes there. If you'd rather see file paths in the list, `<Space>uR` (logseq-gardener), R for rows, switches between paths and page names.
			- The picker is snacks.nvim's, the one LazyVim uses: typing filters the list, and Enter opens the selected line ([snacks.nvim picker](https://github.com/folke/snacks.nvim/blob/main/docs/picker.md)). Type `smoothie`. The line on [[Foods/Fruits/Apple]], `Goes well with [[Foods/Fruits/Banana]] in a smoothie`, moves to the top of the list and is selected. The landing page's line about namespaces can stay in the list below it, because the filter matches the letters of `smoothie` in order, even with other letters between them. logseq-gardener also lets the filter read the page name that starts each line, as well as the file's path, so typing `Apple` keeps that line too, because it's on the apple page. Press Enter to open the apple page on that line.
			- Press [`Ctrl-o`]([[lsg/Keymap/Ctrl-o]]) to come back to the link to the banana page, as you did in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]].
		- ### 2. List what links to the page you're on
			- Put the cursor on any word of this sentence and press `gr`. With the cursor in plain text, logseq-gardener lists the places that link to the page you're on, this lesson.
			- Type `02-Follow` and press Enter. You're on the last line of lesson 02, the one that sent you here. Press `Ctrl-o` to come back.
			- Logseq lists the same places under Linked References at the bottom of the page. In Neovim, `gr` lists them from any line, so I press it whenever I wonder where else a page comes up.
		- ### 3. Find where a page's name is written in plain text
			- [`gr`]([[lsg/Keymap/gr]]), which you pressed in steps 1 and 2, finds only links: a page's name between `[[` and `]]`. A name written as plain text doesn't count, and my journals are full of those. On many days this December, my journal has a block that says only logseq-gardener, with that day's notes on this tool under it, and I never put brackets around the name. If I made a page called logseq-gardener today, its Linked References in Logseq would be empty, and so would `gr`'s list.
			- Logseq lists those blocks under Unlinked References, below Linked References: each block where the page's name, or one of its aliases, appears without brackets ([Logseq 0.10.15's code for Unlinked References](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L256-L292)). When I make a page, I open its Unlinked References first and turn each block's mention into a link, so the block moves up into Linked References.
			- This sentence names Foods/Fruits/Cherry without brackets, so it mentions the page without linking it.
			- This one has the name in lower case: foods/fruits/cherry.
			- The cherry page is [[Foods/Fruits/Cherry]]. Type `/Cherry]` and press Enter. The cursor lands inside the link. Press `gd` to open the page.
			- On the cherry page, press `\u`, for **u**nlinked. `\` is LazyVim's [[lsg/Local-Leader]], which starts logseq-gardener's keymaps. A list opens across the bottom of the window with two lines from this lesson, each starting with this lesson's page name: the sentence that begins `This sentence names` and the one that begins `This one has the name`. `\u` matches a page's name in any letter case, so it lists the lower-case one too. `:Lsg unlinked` does the same.
			- That list is Vim's quickfix list, a list of places in your files to visit one by one. The name comes from Vim's edit, compile and fix loop: a compiler's error messages fill the list, and you jump to each error in turn to fix it ([`:help quickfix`](https://neovim.io/doc/user/quickfix.html)). logseq-gardener fills it with the blocks that mention a page, and the fix at each one is to turn the mention into a link.
			- The cursor is in the quickfix list, on its first line. Press Enter. You're back in this lesson, on the cherry page's name in the sentence that begins `This sentence names`.
			- Press `]q` (LazyVim), for the next place in the **q**uickfix list. The cursor moves to the name in lower case in the sentence that begins `This one has the name`. Press `[q` (LazyVim) to go back to the previous place. In LazyVim, `]` moves forward and `[` moves back, and the letter after the bracket names what you move through ([LazyVim's keymaps](https://www.lazyvim.org/keymaps)). These two work from any window while the list is filled, so in my own graph I keep the list open, link one mention, and press `]q` for the next.
			- Press `<Space>xq` (LazyVim) to close the quickfix list, **q** for **q**uickfix. `<Space>x` starts LazyVim's keymaps for lists of problems and places, and which-key shows the group as `diagnostics/quickfix`; I know no mnemonic for its `x`. Press `<Space>xq` again and the same list opens; press it once more to close it. Vim's own command for closing it is `:cclose` ([`:help :cclose`](https://neovim.io/doc/user/quickfix.html#%3Acclose)).
			- If this were your own graph, you'd now make each mention a link: type `[[` before the name and `]]` after it, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]] shows. The block would then show up in `gr`'s list and under Linked References, and leave `\u`'s list. Here, leave both sentences as they are. This graph is the copy of the docs that lazy.nvim downloaded with the plugin, and in the Navigate part of the book you save nothing in it.
		- ### 4. See the pages under a namespace
			- The pages about fruit sit under [[Foods/Fruits]] in a namespace. Type `/Fruits]` and press Enter. The cursor lands inside that link. Press `gd`.
			- On the first line of [[Foods/Fruits]], grey text reads `3 pages under Foods/Fruits`. logseq-gardener draws that grey text, which Neovim calls a code lens ([`:help lsp-codelens`](https://neovim.io/doc/user/lsp.html#lsp-codelens)). The number is how many pages Logseq lists under Hierarchy at the bottom of the page.
			- Press `\h`, for **h**ierarchy. The picker carries the page's name as its title. It lists `↑ Foods`, the page one level up, and then the three fruit pages. `:Lsg hierarchy` does the same. Type `Cherry` and press Enter to open [[Foods/Fruits/Cherry]].
			- Press `\yp`, for **y**ank **p**age, to copy this page's full name, namespace included, ready to paste between `[[` and `]]`. `:Lsg name` does the same. In Vim, `y` copies, and logseq-gardener's keys that copy start with `\y`.
			- Press `Ctrl-o` twice: once back to [[Foods/Fruits]], and once back here.
		- ### 5. See the pages linked to and from a page
			- `gr` lists the places that link to a page, but not the pages the page links to. Logseq shows both in its right sidebar: the Page graph button draws the page, the pages it links to and the pages that link to it ([Logseq 0.10.15's code for the Page graph](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L876-L889)).
			- The banana page is [[Foods/Fruits/Banana]]. Type `/Banana]` and press Enter. The cursor lands inside that link. Press `gd`.
			- Press [`\g`]([[lsg/Keymap/Backslash-g]]), for **g**raph, as Logseq's `g g` opens its graph view ([Logseq 0.10.15's keyboard shortcuts](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L448-L449)). A picker titled with the banana page's name lists the pages the Page graph would draw around the banana page. The arrow before each name says which way the link goes: `→` for a page the banana page links to, `←` for a page that links to the banana page, and `↔` for both. `↔ Foods/Fruits/Apple` is there because each of the two pages links to the other. `(tag)` marks a page in the banana page's `tags::`, and `(no file)` marks a page that has no file yet. `:Lsg graph` does the same.
			- Type `Apple` and press Enter to open [[Foods/Fruits/Apple]]. Press `Ctrl-o` twice: once back to the banana page, and once back here.
			- Logseq's Page graph leaves out the journals that link to a page until you turn on its Show Journals switch. [`\G`]([[lsg/Keymap/Backslash-Shift-g]]), with Shift for the larger graph, adds them. To see the graph drawn, press [`\v`]([[lsg/Keymap/Backslash-v]]) to view the page in a browser, where the right sidebar has the Page graph button.
		- ### 6. Read the blocks that link to a page, with the blocks nested under them
			- [`gr`]([[lsg/Keymap/gr]]) shows one line for each place that links to a page. Under Linked References, Logseq shows more: each whole block that links to the page, below the blocks it's nested in, with the blocks nested under it ([Logseq 0.10.15's code for Linked References](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L189-L245)). When my journal links a page, the blocks nested under the link usually hold what I wrote about it that day, so this is the list I read.
			- The banana page is [[Foods/Fruits/Banana]]. Type `/Banana]` and press Enter. The cursor lands inside that link. Press `gd`.
			- On the banana page, press [`\L`]([[lsg/Keymap/Backslash-Shift-l]]) (logseq-gardener), for **L**inked references. It's a capital because [`\l`]([[lsg/Keymap/Backslash-l]]) opens the link menu, and it pairs with the `\u` you pressed in step 3 for unlinked ones. `:Lsg linked` does the same.
			- A window opens below the banana page, with the cursor in it. Its first line starts with `# Foods/Fruits/Banana` and says how many blocks link to the page. Each block that links to the banana page sits under a line that starts with `##` and names the block's page, then the blocks it's nested in, each after a `›`. The first is `## Foods/Fruits/Apple`, with the block `- Goes well with [[Foods/Fruits/Banana]] in a smoothie` under it. Below it in the same window, the line that starts `## Logseq/Awesome` holds a block about namespaces with the code block nested under it, which `gr`'s list doesn't show.
			- In your own graph, you can change a block in this window and save with `:w`, which saves each block you changed to its own page. Here, as in step 3, change nothing.
			- Put the cursor on the line `- Goes well with [[Foods/Fruits/Banana]] in a smoothie` and press Enter (logseq-gardener). The apple page opens in this window, on that block. Press `Ctrl-o` to come back to the linked references.
			- Press `Ctrl-w c` to close the window, as you closed the split in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. The cursor is back on the banana page. Press `Ctrl-o` to come back here.
	- ## What You've Learned
		- `gr` lists the places that link to a page, from its link or from anywhere on the page itself; `\u` lists the places that name it without a link, in the quickfix list, where `]q` and `[q` step through them; `\h` lists the pages under a namespace and the page one level up; `\g` lists the pages linked to and from a page; `\yp` copies a page's full name; and `\L` opens the blocks that link to a page, each with the blocks nested under it, in a window below the page.
		- Answer from memory, then open the answer to check. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], and [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] shows how to write and review cards in your own graph.
			- Which keymap lists the places that link to the page you're on? #card
			  collapsed:: true
				- `gr`, for **g**o to **r**eferences, with the cursor on plain text.
			- Which keymap finds the places that name a page without linking it? #card
			  collapsed:: true
				- `\u`, for **u**nlinked, or `:Lsg unlinked`. The places open in the quickfix list.
			- How do you step to the next place in the quickfix list, and back again? #card
			  collapsed:: true
				- `]q` for the next place and `[q` for the previous one, **q** for **q**uickfix. `<Space>xq` closes the list and opens it again.
			- How do you open a page under a namespace when you don't remember its name? #card
			  collapsed:: true
				- `\h`, for **h**ierarchy, on the namespace page, or `:Lsg hierarchy`, and choose the page in the picker.
			- Which keymap lists the pages a page links to and the pages that link to it? #card
			  collapsed:: true
				- `\g`, for **g**raph, or `:Lsg graph`. `\G` adds the journals that link to the page.
			- Which keymap copies the full name of the page you're on? #card
			  collapsed:: true
				- `\yp`, for **y**ank **p**age, or `:Lsg name`.
			- Which keymap shows the blocks that link to a page, each with the blocks nested under it? #card
			  collapsed:: true
				- `\L`, for **L**inked references, or `:Lsg linked`. It opens them in a window below the page, and `:w` there saves each block you changed to its own page.
		- Before you go on, try it on your own: press `gr` on [[lsg/Graph]], open a page that links to it, and come back with `Ctrl-o`.
		- Next, in the last lesson of the Navigate part, you'll find a page by its name, a keymap by what it does, and a block on a long page: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. Put the cursor inside that link and press `gd`.
