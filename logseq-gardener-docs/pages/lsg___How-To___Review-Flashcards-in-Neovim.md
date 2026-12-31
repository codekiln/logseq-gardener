tags:: [[Diataxis/How-To]]
see-also:: [[lsg/Ref/Logseq-Desktop-in-Neovim/Flashcards]], [[lsg/Ref/Neovim-Cheat-Sheet]], [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]]

- # How To Review Flashcards in [[Neovim]]
	- ## Overview
		- Review the `#card` blocks of your [[Logseq]] graph in LazyVim, with the keys Logseq's own review uses. Each score writes the schedule Logseq Desktop 0.10.15 writes, so the card comes due in Logseq when Logseq itself would have scheduled it, and the reverse.
	- ## Prerequisites
		- LazyVim with `lsg`'s Neovim plugin, set up as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] shows, and a page of your graph open.
		- At least one card: a block with `#card` at its end and the answer in its children. A word written as `{{cloze answer}}` stays hidden until the review reveals it.
		- To make a deck, write a block such as `{{cards [[vim]]}}` on any page. `/cards` and `/cloze` write the braces of a deck and a cloze. The deck holds the cards that the query after `cards` matches, here the cards that link to `[[vim]]`.
	- ## Main Steps
		- ### 1. Choose a deck
			- Press [`\f`]([[lsg/Keymap/Backslash-f]]), **f** for flashcards, the same letter as Logseq's own `g f`. `\` is LazyVim's [[lsg/Local-Leader]], which starts lsg's keymaps. With the cursor on a `{{cards}}` block, the review of that deck opens. Anywhere else, a picker lists each `{{cards}}` deck of the graph as its query and `due/total`, then `All`. Pick one.
			- To skip the picker, type `:Lsg cards [[deck]]` or `:Lsg cards All`. `Tab` completes the deck names.
			- **If the window says `No cards due in` the deck**, every card is scheduled for later. The window says when the next one is due.
		- ### 2. Review each card
			- A floating window shows the card's page and parent blocks, then its front. Its title counts the cards still due, and its footer lists the keys you can press now.
			- Recall the answer, then press `s` to show it. A card with `{{cloze}}` hides each cloze as `[...]` until `s` reveals it.
			- Score the card: `r` when you remembered it, `t` when it took a while, `f` when you forgot it. The next due card appears. `q` closes the window.
			- When [`\f`]([[lsg/Keymap/Backslash-f]]) opened the review on a `{{cards}}` block, scoring the last card writes a summary under that block, as Logseq does: `Summary: 3 items, 3 review counts [[Dec 29th, 2026]]`, with how many cards you remembered and forgot under it. A review of a deck you named or picked writes none.
			- **Review in one app at a time.** Logseq Desktop keeps `logseq/srs-of-matrix.edn` in memory while the graph is open and writes it when its own review ends, replacing what Neovim wrote. Logseq reads a changed page again, so each card keeps the `card-*` lines of its last review, whichever app wrote them.
	- ## Optional Steps
		- ### Preview or shuffle a deck
		  collapsed:: true
			- If you want to read the whole deck, bring a card back early, or change the order, use the preview and shuffle keys.
			- Press `P`, for **P**review, to read every card of the deck, due or not, as Logseq's `Toggle preview mode` button does. The title shows `preview` and the card's place, such as `preview 2/18`. `s` shows the answers and then hides them, and `n` moves to the next card. A preview gives no scores. Press `P` again to go back to the due cards.
			- In a preview, press `R`, for **R**eset, to make the card on screen due now. lsg writes the values Logseq's `Reset` button writes: `card-last-interval:: -1`, `card-repeats:: 0`, `card-ease-factor:: 2.5`, and `nil` for the other three `card-*` lines.
			- Press `S`, for **S**huffle, to put the cards after the one on screen in a random order, as Logseq's `Toggle random mode` button does. The title shows `shuffled`. Press `S` again to put them back in the deck's order.
		- ### Check the schedule
		  collapsed:: true
			- If you want to see when a card comes due again, or what a score wrote, open the card's page.
			- Under the card, six `card-*` lines hold the new schedule, such as `card-next-schedule:: 2026-12-25T15:00:00.000Z` four days after a first Remembered. A Forgotten card is due at your next midnight. Each score also updates `logseq/srs-of-matrix.edn`, the file where Logseq keeps the numbers it adjusts after every review to space out your cards. Logseq Desktop reads the same file.
			- When the page is open in Neovim with unsaved changes, lsg adds the new lines to that buffer beside your changes and the review window shows a message naming the page. Save the page to keep the schedule.
