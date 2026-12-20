tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]

- # Plan for the LazyVim Logseq Book
	- ## How The Lessons Are Written
		- Each lesson starts in the LazyVim the reader uses every day, with the plugin installed, and in the reader's own [[lsg/Graph]]. That is how codekiln, the book's first reader, works. A reader who wants a practice copy of this documentation graph opens a collapsed section at the end of lesson 01, which says why a reader would choose it.
		- Each lesson opens its steps with where the reader should be and what the screen shows, and a way back when it doesn't match.
		- Each key, command and behaviour says where it comes from: Vim, Neovim, LazyVim or one of its plugins, or logseq-gardener. Standard Vim keys are a prerequisite, and [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) helps a reader learn them.
		- Each keymap the book introduces gets a reason, a mnemonic or, when it has none, an honest note and where the key comes from, so it is easier to recall.
		- Each lesson ends with questions to answer from memory, each with its answer hidden until the reader opens it, because recalling a keymap fixes it better than rereading.
		- Each lesson shows what the screen looks like, and says what to try when it looks different.
		- When a step would have needed a workaround, we changed the plugin instead, so the reader has nothing extra to remember. The first time we worked through the lessons, we changed the plugin to start a new journal with a bullet, to add the space after a lone `-` when you type the next character, and to keep blink.cmp's Markdown snippets out of a graph so that Enter starts a block.
	- ## What Comes Next
		- Chapters for finding pages (`<Space>sS`, `<Space>ss`), tasks, renaming and merging pages, and block references, each as a short lesson in the same shape.
		- A skill that guides a learner through the chapters with an AI agent beside Neovim, with the same checks, on any AI engine.
		- The lessons inside Neovim, as [Issue #1197 · Take the lsg tutorial inside Neovim with :Tutor lsg, and find it from :help lsg](https://github.com/codekiln/logseq-gardener/issues/1197) proposes. Each step is one action and what the reader sees after it, and makes sense without the steps around it, so we can copy the steps into a `:Tutor` file unchanged.
		- Known rough spots are filed as issues labelled `docs`; each names the steps to reproduce and the smoother behavior.
