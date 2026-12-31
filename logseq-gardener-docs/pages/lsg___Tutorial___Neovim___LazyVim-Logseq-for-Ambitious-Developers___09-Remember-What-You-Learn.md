tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/How-To/Review-Flashcards-in-Neovim]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Remember What You Learn
	- ## Introduction
		- Writing something down in a knowledge garden keeps it on the page; reviewing it as a flashcard keeps it in your memory.
		- In today's [[lsg/Journal]], you'll write a block `Keymaps to remember in [[LazyVim]]` with two flashcards under it ([Logseq's documentation on flashcards](https://docs.logseq.com/#/page/flashcards)), make a deck that holds them, and review each card for the first time, which schedules when it comes back.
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
				- In Neovim, run `:vertical Lsg tutorial 09` (logseq-gardener), then `:setlocal winfixbuf` (Neovim), then press `Ctrl-w h` (Vim) and [`\jj`]([[lsg/Keymap/Backslash-jj]]) (logseq-gardener) to open today's journal. This lesson adds its blocks after the last line of the journal, whatever that line holds.
		- ### 1. Write a card
			- Press `G` (Vim) to go to the last line, such as `- {{query (task LATER NOW)}}`, and [`o`]([[lsg/Keymap/o]]) (logseq-gardener) to start a new block below it, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]. Type `Keymaps to remember in [[LazyVim`. LazyVim's mini.pairs types the closing `]]` for you ([LazyVim's coding plugins](https://www.lazyvim.org/plugins/coding)), as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]]. Press `Esc`. Keep this block; in step 3 its link puts the cards under it in one deck.
			- Press `o`, then [`Tab`]([[lsg/Keymap/Tab]]) (logseq-gardener) to nest the new block under `Keymaps to remember in [[LazyVim]]`. Type `Which keymap marks a task done in one press? #card`. As you type `#card`, the completion menu lists `card` first, marked `built-in page`. Press `Esc` to close the menu and go back to Normal mode.
			- Press `o` and `Tab` again, and type `` `\d`, for **d**one ``. Press `Esc`. The journal ends with:
				- ```text
				  - {{query (task LATER NOW)}}
				  - Keymaps to remember in [[LazyVim]]
				  │ - Which keymap marks a task done in one press? #card
				  │ │ - `\d`, for **d**one
				  ```
			- `- Which keymap marks a task done in one press? #card` is a flashcard. In Logseq, any block that links the page `card`, most often with the tag `#card`, is a card. The block is the question, the card's front, and the blocks nested under it are the answer, its back ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs)). I write a card where the thing I want to remember came up, the way I make a task where I wrote it in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]].
		- ### 2. Write a card with a gap in it
			- The cursor is on the answer, `` - `\d`, for **d**one ``. Press `o` to start a block below it, and [`Shift-Tab`]([[lsg/Keymap/Shift-Tab]]) (logseq-gardener) to lift it out one level, so it sits beside the first card. Type `` `\t` makes a block a ``, then a space and `/clo`, and press Enter on `Cloze` in the completion menu (LazyVim, blink.cmp). logseq-gardener removes `/clo` and writes `{{cloze }}` with the cursor before the closing `}}`, as Logseq's `/Cloze` does ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L775-L777)). Type `task`, press `Esc`, then `A` (Vim) to type at the end of the line, and type a space and `#card`. Press `Esc`:
				- ```text
				  - Keymaps to remember in [[LazyVim]]
				  │ - Which keymap marks a task done in one press? #card
				  │ │ - `\d`, for **d**one
				  │ - `\t` makes a block a {{cloze task}} #card
				  ```
			- `{{cloze task}}` is a cloze: the review window shows `...` in place of `task`, and you recall the hidden word. A cloze card needs no answer under it, because its answer is the hidden word. The name comes from the [cloze test](https://en.wikipedia.org/wiki/Cloze_test), a reading test that leaves words out of a passage.
		- ### 3. Make a deck
			- Press `o`, then `Shift-Tab` to lift the block back to the left edge. Type `/cards` and press Enter on `Cards` in the completion menu. logseq-gardener writes `{{cards }}` with the cursor before `}}`, as Logseq's `/Cards` does ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L771-L773)). Type `[[LazyVim]]`: mini.pairs types the closing `]]` after `[[`, and typing `]]` steps over it, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]]. Press `Esc`, and run `:w` (Vim) to save the journal. The line reads `- {{cards [[LazyVim]]}}`.
			- `{{cards [[LazyVim]]}}` is a deck: it holds every card that links `[[LazyVim]]`, through its own text, through a block it sits under, or by being on the page `LazyVim`. Both cards sit under `Keymaps to remember in [[LazyVim]]`, so the deck holds them. If your graph already has cards that link `[[LazyVim]]`, the deck holds those too. Logseq Desktop shows a deck as a box with the first card's question and a button that starts the review ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L513)); in Neovim the line stays as you typed it.
		- ### 4. Review the deck
			- With the cursor still on `{{cards [[LazyVim]]}}`, press `\f` (logseq-gardener), for **f**lashcards, the same letter as Logseq's `g f`, which opens Logseq's review ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs)). `\` is LazyVim's [[lsg/Local-Leader]] ([LazyVim's options](https://www.lazyvim.org/configuration/general#options)), which starts logseq-gardener's keymaps. On a deck's line, `\f` reviews that deck, as a click on the deck's box does in Logseq Desktop ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L697-L700)). If Logseq Desktop has this graph open, close it first: it keeps the review's numbers in memory and would replace the ones you score here when its own next review ends.
			- A window opens in the middle of the screen. Its title reads `Flashcards: [[LazyVim]] · 2 due`: two cards, both due, because a new card is due at once. If your graph already had cards that link `[[LazyVim]]`, the count includes them, and the review shows them among yours. The first line is the card's path, such as `2026-12-22 › Keymaps to remember in [[LazyVim]]`, with today's date written as your graph writes a journal's title. Under it is the question, `Which keymap marks a task done in one press?`, without its tag. The window's bottom edge lists the keys you can press now: `s Show answers`, `P Preview`, `S Shuffle` and `q Close`. Step 7 comes back to the capital letters.
			- Answer the question without looking. Then press `s` (logseq-gardener), for **s**how. The answer, `\d, for done`, appears under the question as a Markdown bullet, and the bottom edge now lists `f Forgotten`, `t Took a while to recall` and `r Remembered`. These are the keys of Logseq's own review, each the first letter of its button ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L456-L499)): **f**orgotten, **t**ook a while and **r**emembered. Press `r`.
			- The cloze card appears, and the title reads `1 due`. The gap shows as three dots: `\t makes a block a ...`. The bottom edge lists `s Show clozes`. Recall the hidden word, and press `s`. The dots become the word `task`. This time, pretend you forgot: press `f`, for **f**orgotten.
			- The window shows `Congrats, you've reviewed all the cards for this query, see you next time! 💯`, Logseq's own message, and under it `Wrote a review summary under the deck.` Press `q`, for **q**uit, to close the window.
			- Under the deck's line, logseq-gardener wrote the summary Logseq Desktop writes when you finish a review you opened from a deck ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L366-L383)), and saved the journal. The date is today's, written as your graph writes a journal's title:
				- ```text
				  - {{cards [[LazyVim]]}}
				  │ - Summary: 2 items, 2 review counts [[2026-12-22]]
				  │ │ - Remembered:   1 (50%)
				  │ │ - Forgotten :   1 (50%)
				  ```
			- `Remembered` counts both `r` and `t`. Each review you finish from the deck's line adds a summary at the top, so the newest comes first. I read a deck's summaries to see whether I still remember its cards. A review of a deck you name or pick, as in step 6, writes no summary, as Logseq's review from `g f` writes none.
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
			- When I open Logseq Desktop on the same graph, the cards come due there on the same days, and a card I score in Logseq Desktop comes due in Neovim on the same day. I review in one app at a time, for the reason step 4 gives; [[lsg/How-To/Review-Flashcards-in-Neovim]] has the details.
		- ### 6. Choose a deck, or name one
			- Press `k` (Vim) to move the cursor up to `card-last-score:: 1`, the cloze card's last line, and press `\f`. Away from a deck, `\f` opens a picker titled `Review flashcards`. It lists each deck of your graph with how many of its cards are due out of how many it holds, then `All`, every card in the graph. The row `[[LazyVim]]  0/2` is your deck, with no card due, because you just reviewed both. If your graph already had cards that link `[[LazyVim]]`, the row counts them too. Press `Esc` twice to close the picker, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. `:Lsg cards` (logseq-gardener) with no deck does what `\f` does.
			- Type `:Lsg cards [[LazyVim]]` and press Enter. The review window opens on the deck without the picker. It shows `No cards due in [[LazyVim]].`, `The deck holds 2 cards.` and `The next card is due` with the cloze card's date: your next midnight written in UTC, such as `2026-12-23T05:00:00.000Z` in New York. Press `q` to close the window.
			- I keep a deck for each tool I'm learning, and I review the one I'm about to use. `:Lsg cards All` reviews every card in the graph. You don't have to type a deck's name: after `:Lsg cards `, press `Tab` (LazyVim, blink.cmp). The menu lists each deck, then `All`, and `Tab` writes the first deck on the command line. Press `Tab` again for the next one, or type `[[La` first to narrow the menu.
		- ### 7. Read a deck's cards before they're due
			- Run `:Lsg cards [[LazyVim]]` again. The window shows `No cards due in [[LazyVim]].`, and its bottom edge lists `P Preview`, `S Shuffle` and `q Close`.
			- Press `P` (logseq-gardener; that's `Shift+p`), for **P**review. The title changes to `Flashcards: [[LazyVim]] · preview 1/2`, and the window shows your first card, `Which keymap marks a task done in one press?`, though it isn't due. Preview is the `Toggle preview mode` button of Logseq's review, which shows every card of a deck, due or not ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L657-L677)). The bottom edge lists `s Show answers`, `n Next` and `R Reset`, and no scores: a preview leaves each card's schedule as it is. Press `s` to show the answer, and `s` again to hide it.
			- Press `S` (logseq-gardener; that's `Shift+s`), for **S**huffle. The title adds `shuffled`: the cards after the one on screen now come in a random order, as with the `Toggle random mode` button of Logseq's review ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L679-L703)). With two cards, only one comes after the one on screen, so the order can't change yet. I shuffle a deck once I've reviewed it a few times, so I stop recalling a card from the card before it. Press `S` again, and `shuffled` goes away.
			- Press `n` (logseq-gardener), for **n**ext, the key of the `Next` button in Logseq's preview ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L470-L477)). The cloze card appears, and the title reads `preview 2/2`. You forgot this card in step 4, and it isn't due until your next midnight. To review it now, press `R` (logseq-gardener; that's `Shift+r`), for **R**eset. The window says `Reset: this card is due now.`, and in the journal, logseq-gardener rewrote the card's six `card-` lines with the values Logseq's `Reset` button writes, such as `card-repeats:: 0` ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L115-L122)). `R` works only in a preview, where Logseq shows its `Reset` button.
			- Press `P` again to leave the preview. The title reads `Flashcards: [[LazyVim]] · 1 due`, and the cloze card is back with its three dots. Recall the hidden word, and press `s`. The dots become the word `task`. Press `r`, then `q` to close the window. The capital letters switch how the review runs, and the lowercase letters act on the card on screen.
		- ### 8. Find the book's own cards
			- Press `Ctrl-w l` (Vim) to move to this lesson's window, and press `G` to go to its end. Each question under What You've Learned ends with `#card`: every question to answer from memory in this book is a card. The block that starts `Press Ctrl-w l` links [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], the book's first page, and that page has the deck `{{cards [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]}}`, which holds every question of every lesson.
			- On the book's website, that deck has a `Review cards` button, and the review takes the same keys, `s`, `f`, `t` and `r`. The website forgets your scores when you reload the page.
			- You can review the same deck in Neovim. `:Lsg tutorial` opened this lesson from your own copy of the book, so a score writes its `card-` lines into that copy, and `:Lazy update` (LazyVim, lazy.nvim) still updates the plugin. With the cursor in this lesson's window, press [`\f`]([[lsg/Keymap/Backslash-f]]) (logseq-gardener) and pick `[[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]`. Review a card or two with `s` and a score, as in step 4, then press `q` to close the review window. The scores stay in your copy, so those cards come due on the days their schedules say.
			- Press `Ctrl-w h` to move back to the journal.
		- ### 9. Keep the cards
			- logseq-gardener saved the journal after each score, so the cards and their schedules are on disk. Keep them, and review `[[LazyVim]]` with `\f` when its cards come due. If you'd rather not keep them, put the cursor on `- Keymaps to remember in [[LazyVim]]`, press `zc` (Vim) to fold the block with its cards, and `dd` (Vim) to delete the fold whole ([`:help fold-behavior`](https://vimhelp.org/fold.txt.html#fold-behavior)). Then press `zc` and `dd` on `- {{cards [[LazyVim]]}}`, which fold the deck with its summary and delete both, and run `:w`. In the practice graph, they go when you delete the copy, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] says.
	- ## What You've Learned
		- You can now keep what you want to remember as flashcards, where you wrote it. A block with `#card` is a card: the block is the question and the blocks under it the answer, and `{{cloze …}}` hides a word for you to recall. `{{cards [[page]]}}` makes a deck of the cards that link the page. `/cloze` and `/cards` write the braces for you. [`\f`]([[lsg/Keymap/Backslash-f]]) reviews the due cards of the deck under the cursor, or picks a deck first: `s` shows the answer, and `f`, `t` and `r` score it. When you score the last card of a review you opened on the deck's line, logseq-gardener writes Logseq's `Summary:` block under the deck. `:Lsg cards [[page]]` reviews the deck you name, without the picker. In the review, `P` previews every card of the deck, `n` moves to the next one and `R` resets a card's schedule, and `S` shuffles the cards still to come. Each score writes the card's next date in its `card-` lines, as Logseq Desktop does.
		- Press `Ctrl-w l` (Vim) to move to this lesson's window. Answer from memory, then press `za` (Vim) on a question to check, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]. `za` changes this page, so run `:edit!` (Vim) when you've checked them.
			- What makes a block a flashcard, and where does its answer go? #card
			  collapsed:: true
				- The tag `#card`, or any link to the page `card`. The block is the question, and the blocks nested under it are the answer.
			- How do you hide a word of a card for the review to ask about? #card
			  collapsed:: true
				- Write it as `{{cloze word}}`. `/cloze` writes the braces.
			- How do you make a deck of the cards that link a page? #card
			  collapsed:: true
				- Write a block `{{cards [[page]]}}`. A card links the page through its own text, a block it sits under, or by being on that page.
			- Which keymap reviews a deck, and which keys show the answer and score the card? #card
			  collapsed:: true
				- `\f` (logseq-gardener), for **f**lashcards, then `s` to **s**how the answer, and `f` for **f**orgotten, `t` for **t**ook a while to recall or `r` for **r**emembered to score it.
			- How do you review one deck without the picker? #card
			  collapsed:: true
				- Press `\f` with the cursor on its `{{cards}}` block, or run `:Lsg cards [[page]]`, or `:Lsg cards All` for every card.
			- In the review window, which keys read a deck before it's due, and which shuffle it? #card
			  collapsed:: true
				- `P` for **P**review shows every card of the deck, `n` for **n**ext moves on and `R` for **R**eset makes a card due now. `S` for **S**huffle shuffles the cards still to come.
			- Where does a card's next review date go? #card
			  collapsed:: true
				- In the `card-next-schedule` line, one of six `card-` lines logseq-gardener writes under the card's first line, as Logseq Desktop does.
		- Next you'll rename, merge and split pages as your garden grows. In this lesson's window, run `:edit! %:h/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___10-Tend-the-Garden.md` to open [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/10-Tend-the-Garden]] in this window, as at the end of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]].
