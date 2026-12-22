tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/How-To/Review-Flashcards-in-Neovim]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Remember What You Learn
	- ## What You'll Create
		- In today's [[lsg/Journal]], a block `Keymaps to remember in [[LazyVim]]` with two flashcards under it, a deck that holds them, and the first review of each card, which schedules when it comes back.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]] is done, and it ended with today's journal in the left window and this lesson in the right one.
	- ## Learning Goals
		- You'll turn something you want to remember into a question and its answer, where you wrote it, in the middle of a day's thoughts.
		- You'll review your questions when each one is due, so you spend time on the ones you forget and little on the ones you know.
		- You'll see when each card comes back, saved beside the card in your own page, where Logseq reads it too.
	- ## Steps
		- ### Where you are
			- In Neovim, in your graph's folder, with today's journal in the left window and this lesson in the right one. Press `Ctrl-w h` (Vim) to move to the left window, in Normal mode: the bottom left of the screen shows `NORMAL`. If it shows `INSERT`, press `Esc`. The journal ends with the tasks and the query you wrote in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]]:
				- ```text
				  - LATER [#A] Ask Sam which page to read next
				  - LATER [#B] Write the first page of the project log
				  - {{query (task LATER NOW)}}
				  ```
			- If your screen shows something else, quit with `:qa` (Vim) and open the two windows again:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
				- In Neovim, run `:vsplit ~/.local/share/nvim/lazy/logseq-gardener/logseq-gardener-docs/pages/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___09-Remember-What-You-Learn.md` (Vim), then `:setlocal winfixbuf` (Neovim), then press `Ctrl-w h` (Vim) and [`\jj`]([[lsg/Keymap/Backslash-jj]]) (logseq-gardener) to open today's journal. This lesson adds its blocks after the last line of the journal, whatever that line holds.
		- ### 1. Write a card
			- Press `G` (Vim) to go to the last line, `- {{query (task LATER NOW)}}`, and [`o`]([[lsg/Keymap/o]]) (logseq-gardener) to start a new block below it, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]. Type `Keymaps to remember in [[LazyVim`. LazyVim's mini.pairs types the closing `]]` for you, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]]. Press `Esc`. Keep this block; in step 3 its link puts the cards under it in one deck.
			- Press `o`, then [`Tab`]([[lsg/Keymap/Tab]]) to nest the new block under `Keymaps to remember in [[LazyVim]]`. Type `Which keymap marks a task done in one press? #card`. As you type `#card`, the completion menu lists `card` first, marked `built-in page`. Press `Esc` to close the menu and go back to Normal mode.
			- Press `o` and `Tab` again, and type `` `\d`, for **d**one ``. Press `Esc`. The journal ends with:
				- ```text
				  - {{query (task LATER NOW)}}
				  - Keymaps to remember in [[LazyVim]]
				  │ - Which keymap marks a task done in one press? #card
				  │ │ - `\d`, for **d**one
				  ```
			- `- Which keymap marks a task done in one press? #card` is a flashcard. In Logseq, any block that links the page `card`, most often with the tag `#card`, is a card. The block is the question, the card's front, and the blocks nested under it are the answer, its back ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs)). I write a card where the thing I want to remember came up, the way I make a task where I wrote it in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]].
		- ### 2. Write a card with a gap in it
			- The cursor is on the answer, `` - `\d`, for **d**one ``. Press `o` to start a block below it, and [`Shift-Tab`]([[lsg/Keymap/Shift-Tab]]) to lift it out one level, so it sits beside the first card. Type `` `\t` makes a block a {{cloze task}} #card ``. LazyVim types the closing `}}` after `{{`, and typing `}}` steps over it, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]]. Press `Esc`:
				- ```text
				  - Keymaps to remember in [[LazyVim]]
				  │ - Which keymap marks a task done in one press? #card
				  │ │ - `\d`, for **d**one
				  │ - `\t` makes a block a {{cloze task}} #card
				  ```
			- `{{cloze task}}` is a cloze: the review hides the word `task` and asks you to fill the gap. A cloze card needs no answer under it, because its answer is the hidden word. The name comes from the [cloze test](https://en.wikipedia.org/wiki/Cloze_test), a reading test that leaves words out of a passage.
		- ### 3. Make a deck
			- Press `o`, then `Shift-Tab` to lift the block back to the left edge. Type `{{cards [[LazyVim]]}}` and press `Esc`. Run `:w` (Vim) to save the journal.
			- `{{cards [[LazyVim]]}}` is a deck: it holds every card that links `[[LazyVim]]`, through its own text, through a block it sits under, or by being on the page `LazyVim`. Both cards sit under `Keymaps to remember in [[LazyVim]]`, so the deck holds them. If your graph already has cards that link `[[LazyVim]]`, the deck holds those too. Logseq Desktop shows a deck as a box with the first card's question and a button that starts the review; in Neovim the line stays as you typed it.
		- ### 4. Review the deck
			- Press `\f` (logseq-gardener), for **f**lashcards, the same letter as Logseq's `g f`, which opens Logseq's review ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs)). `\` is LazyVim's [[lsg/Local-Leader]], which starts logseq-gardener's keymaps. A picker titled `Review flashcards` lists each deck of your graph with how many of its cards are due out of how many it holds, then `All`, every card in the graph. The row `[[LazyVim]]  2/2` is the deck you made: two cards, both due, because a new card is due at once.
			- Pick `[[LazyVim]]`: type `Lazy` to narrow the list, and press Enter. A window opens in the middle of the screen. Its title reads `Flashcards: [[LazyVim]] · 2 due`. The first line is the card's path: your journal's title, then `›` and `Keymaps to remember in [[LazyVim]]`. Under it is the question, `Which keymap marks a task done in one press?`, without its tag. The window's bottom edge lists the keys you can press now: `s Show answers` and `q Close`.
			- Answer the question in your head. Then press `s`, for **s**how. The answer, `\d, for done`, appears under the question, and the bottom edge now lists `f Forgotten`, `t Took a while to recall` and `r Remembered`. These are the keys of Logseq's own review, each the first letter of its button. Press `r`, for **r**emembered.
			- The cloze card appears, and the title reads `1 due`. The gap shows as `[...]`: `\t makes a block a [...]`. The bottom edge lists `s Show clozes`. Fill the gap in your head, and press `s`. The hidden word, `task`, appears in place of `[...]`. This time, pretend you forgot: press `f`, for **f**orgotten.
			- The window says `Congrats, you've reviewed all the cards for this query, see you next time! 💯`, Logseq's own message. Press `q` to close the window.
			- `:Lsg cards` (logseq-gardener) does what `\f` does.
		- ### 5. See when each card comes back
			- Look at the journal. Under each card's first line, logseq-gardener wrote six lines that start with `card-`, and saved the journal. Your dates differ from these:
				- ```text
				  │ - Which keymap marks a task done in one press? #card
				  │ │ card-last-interval:: 4
				  │ │ card-repeats:: 1
				  │ │ card-ease-factor:: 2.6
				  │ │ card-next-schedule:: 2026-12-26T20:17:56.436Z
				  │ │ card-last-reviewed:: 2026-12-22T20:17:56.436Z
				  │ │ card-last-score:: 5
				  │ │ - `\d`, for **d**one
				  ```
			- These lines are the card's schedule, the same lines Logseq Desktop writes when you score a card there. `card-next-schedule` says when the card is due again, in UTC: four days after you remembered it the first time, and each time you remember it again, the wait grows. The cloze card, which you forgot, is due at your next midnight. A card you find easy comes back rarely, and a card you keep forgetting comes back often, so your time goes to the cards that need it. Logseq calls the method SM-5 ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs)). Each score also updates the file `logseq/srs-of-matrix.edn` in your graph's folder, where Logseq keeps the numbers that space out your cards. Leave these lines as logseq-gardener wrote them.
			- When I open Logseq Desktop on the same graph, the cards come due there on the same days, and the reverse. I review in one app at a time, because Logseq Desktop keeps `logseq/srs-of-matrix.edn` in memory while the graph is open, as [[lsg/How-To/Review-Flashcards-in-Neovim]] explains.
		- ### 6. Review a deck by name
			- Type `:Lsg cards [[LazyVim]]` and press Enter. The review window opens on the deck without the picker. It says `No cards due in [[LazyVim]].`, `The deck holds 2 cards.` and when the next card is due: the cloze card, at your next midnight, written in UTC. Press `q` to close the window.
			- I keep a deck for each tool I'm learning, and I review the one I'm about to use. `:Lsg cards All` reviews every card in the graph. Typing the deck's name in full avoids a slip: in LazyVim, `Tab` after `[[` leaves an extra `]]` on the command line. See [Issue #1533 · :Lsg cards: Tab after [[ leaves an extra ]] in LazyVim](https://github.com/codekiln/logseq-gardener/issues/1533).
		- ### 7. Find the book's own cards
			- Press `Ctrl-w l` (Vim) to move to this lesson's window, and press `G` to go to its end. Each question under What You've Learned ends with `#card`: every question to answer from memory in this book is a card. The block above the questions links [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], the book's first page, and that page has the deck `{{cards [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]}}`, which holds every question of every lesson.
			- On the book's website, that deck has a `Review cards` button, and the review takes the same keys, `s`, `f`, `t` and `r`. The website forgets your scores when you reload the page.
			- **Not yet:** Neovim can't review the book's deck without changing the plugin's copy of the book: each score would write `card-` lines into a lesson, and lazy.nvim stops updating a plugin whose files changed. See [Issue #1532 · Review the LazyVim Logseq book's flashcards in Neovim without changing the plugin's copy](https://github.com/codekiln/logseq-gardener/issues/1532). Until then, when a question of the book is worth keeping, write it as a card in your own graph, as in step 1.
			- Press `Ctrl-w h` to move back to the journal.
		- ### 8. Keep the cards
			- logseq-gardener saved the journal after each score, so the cards and their schedules are on disk. Keep them, and review `[[LazyVim]]` with `\f` when its cards come due. If you'd rather not keep them, delete the block `- Keymaps to remember in [[LazyVim]]` with the cards under it, and the line `- {{cards [[LazyVim]]}}`, with `dd` (Vim), and run `:w`. In the practice graph, they go when you delete the copy, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] says.
	- ## What You've Learned
		- You can now keep what you want to remember as flashcards, where you wrote it. A block with `#card` is a card: the block is the question and the blocks under it the answer, and `{{cloze …}}` hides a word for you to recall. `{{cards [[page]]}}` makes a deck of the cards that link the page. `\f` picks a deck and reviews its due cards: `s` shows the answer, and `f`, `t` and `r` score it. `:Lsg cards` names the deck. Each score writes the card's next date in its `card-` lines, as Logseq Desktop does.
		- Press `Ctrl-w l` (Vim) to move to this lesson's window. Answer from memory, then press `za` (Vim) on a question to check, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]. `za` changes this page, so run `:edit!` (Vim) when you've checked them.
			- What makes a block a flashcard, and where does its answer go? #card
			  collapsed:: true
				- The tag `#card`, or any link to the page `card`. The block is the question, and the blocks nested under it are the answer.
			- How do you hide a word of a card for the review to ask about? #card
			  collapsed:: true
				- Write it as `{{cloze word}}`.
			- How do you make a deck of the cards that link a page? #card
			  collapsed:: true
				- Write a block `{{cards [[page]]}}`. A card links the page through its own text, a block it sits under, or by being on that page.
			- Which keymap reviews a deck, and which keys show the answer and score the card? #card
			  collapsed:: true
				- `\f` (logseq-gardener), for **f**lashcards, then `s` to **s**how the answer and `f` **f**orgotten, `t` **t**ook a while to recall or `r` **r**emembered to score it.
			- How do you review one deck without the picker? #card
			  collapsed:: true
				- `:Lsg cards [[page]]`, or `:Lsg cards All` for every card.
			- Where does a card's next review date go? #card
			  collapsed:: true
				- In the `card-next-schedule` line, one of six `card-` lines logseq-gardener writes under the card's first line, as Logseq Desktop does.
		- Next, in lesson 10, Tend the Garden, you'll rename, merge and split pages as your garden grows. That lesson isn't written yet; [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] lists the lessons as they're written.
