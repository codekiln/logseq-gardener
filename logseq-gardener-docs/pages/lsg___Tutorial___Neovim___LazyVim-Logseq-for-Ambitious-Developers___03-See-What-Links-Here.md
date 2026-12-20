tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim Cheat Sheet]]

- # Tutorial: See What Links Here
	- ## What You'll Create
		- You'll start from a page and find what connects to it: the places that link to it, the places that name it without a link, and the pages under it in a [[lsg/Namespace]]. Logseq shows these at the bottom of a page as Linked References, Unlinked References and Hierarchy. You only read in this lesson, so the copy of the docs that lazy.nvim downloaded with the plugin stays as it came.
		- When I come back to a page after a few weeks, the pages that mention it often tell me more than the page itself. This is how I find them.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]] is done, and its last step opened this page in Neovim.
	- ## Learning Goals
		- You'll see every place that links to the page you're reading, and open one of them without losing your place.
		- You'll find the places that name a page without linking it, the mentions you'd turn into links.
		- You'll open a page under a [[lsg/Namespace]] when you remember the namespace but not the page's name.
	- ## Steps
		- ### Where you are
			- In Neovim, on this page, in Normal mode: the bottom left shows `NORMAL`. The tab bar shows `lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___03-See-What-Links-Here.md`. You came here with `gd` from the end of lesson 02.
			- The steps use the example pages under [[Foods/Fruits]], one page each for an apple, a banana and a cherry.
		- ### 1. List what links to a page from its link
			- [[Foods/Fruits/Banana]] is the example page about bananas, and other pages link to it.
			- Type `/Banana]` and press Enter. The cursor lands inside the link to the banana page.
			- Press `gr`, for **g**o to **r**eferences. LazyVim maps `gr` to the references of the word under the cursor ([LazyVim's LSP keymaps](https://www.lazyvim.org/keymaps#lsp)), and on a link, logseq-gardener lists every place in the graph that links to the page the link names. A picker titled `Lsp References` opens, with one line for each of those places and a preview of the selected one beside the list. The list also holds the first line of `Foods___Fruits___Banana.md`, the banana page's own file, because `gd` on the link goes there.
			- The picker is snacks.nvim's, the one LazyVim uses: typing filters the list, and Enter opens the selected line ([snacks.nvim picker](https://github.com/folke/snacks.nvim/blob/main/docs/picker.md)). Type `smoothie`. The line on [[Foods/Fruits/Apple]], `Goes well with [[Foods/Fruits/Banana]] in a smoothie`, moves to the top of the list and is selected. The landing page's line about namespaces can stay in the list below it, because the filter matches the letters of `smoothie` in order, even with other letters between them. Press Enter to open the apple page on that line.
			- Press `Ctrl-o` to come back to the link to the banana page, as you did in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]].
		- ### 2. List what links to the page you're on
			- Put the cursor on any word of this sentence and press `gr`. With the cursor in plain text, logseq-gardener lists the places that link to the page you're on, this lesson.
			- Type `02-Follow` and press Enter. You're on the last line of lesson 02, the one that sent you here. Press `Ctrl-o` to come back.
			- Logseq lists the same places under Linked References at the bottom of the page. In Neovim they're one keymap away from any line, so I press `gr` whenever I wonder where else a page comes up.
		- ### 3. Find the mentions that aren't links yet
			- This sentence names Foods/Fruits/Cherry without brackets, so it mentions the page without linking it.
			- The cherry page is [[Foods/Fruits/Cherry]]. Type `/Cherry]` and press Enter. The cursor lands inside the link. Press `gd` to open the page.
			- On the cherry page, press `\u`, for **u**nlinked. `\` is LazyVim's [[lsg/Local-Leader]], which starts logseq-gardener's keymaps. The [quickfix list](https://neovim.io/doc/user/quickfix.html) opens at the bottom of the window with one line, from this lesson: the sentence that begins `This sentence names`. `:Lsg unlinked` does the same.
			- The cursor is in the quickfix list, on that line. Press Enter. You're back in this lesson, on the cherry page's name in that sentence. Close the quickfix list with `:cclose` (Vim, [`:help :cclose`](https://vimhelp.org/quickfix.txt.html#%3Acclose)).
			- In my own graph I'd type `[[` and `]]` around the name now, so the mention becomes a link and `gr` finds it too. Here you'd change the plugin's copy, so leave it.
		- ### 4. See the pages under a namespace
			- The pages about fruit sit under [[Foods/Fruits]] in a namespace. Type `/Fruits]` and press Enter. The cursor lands inside that link. Press `gd`.
			- On the first line of [[Foods/Fruits]], grey text reads `3 pages under Foods/Fruits`. logseq-gardener draws that grey text, which Neovim calls a code lens ([`:help lsp-codelens`](https://neovim.io/doc/user/lsp.html#lsp-codelens)). The number is how many pages Logseq lists under Hierarchy at the bottom of the page.
			- Press `\h`, for **h**ierarchy. A picker titled `Pages under this page` lists the three fruit pages. `:Lsg hierarchy` does the same. Type `Cherry` and press Enter to open [[Foods/Fruits/Cherry]].
			- Press `Ctrl-o` twice: once back to [[Foods/Fruits]], and once back here.
			- These pages also sit next to each other in the graph's folder, which the landing page shows under Why Logseq: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]].
	- ## What You've Learned
		- `gr` lists the places that link to a page, from its link or from anywhere on the page itself; `\u` lists the places that name it without a link; and `\h` lists the pages under a namespace.
		- Answer from memory, then open the answer to check:
			- Which keymap lists the places that link to the page you're on?
				- Answer
				  collapsed:: true
					- `gr`, for **g**o to **r**eferences, with the cursor on plain text.
			- Which keymap finds the places that name a page without linking it?
				- Answer
				  collapsed:: true
					- `\u`, for **u**nlinked, or `:Lsg unlinked`. The places open in the quickfix list.
			- How do you open a page under a namespace when you don't remember its name?
				- Answer
				  collapsed:: true
					- `\h`, for **h**ierarchy, on the namespace page, or `:Lsg hierarchy`, and choose the page in the picker.
		- Before you go on, try it on your own: press `gr` on [[lsg/Graph]], open a page that links to it, and come back with `Ctrl-o`.
		- Next you'll write in your own graph. In [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] you open today's journal and capture a thought, with the lesson open beside your editor as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] shows under Read the Lessons Beside Your Editor. When it's written, lesson 04 (Find a Page, a Keymap and a Fold) will come before lesson 05.
