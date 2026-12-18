tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]

- # Plan for the LazyVim Logseq Book
	- ## How The Lessons Are Written
		- Each lesson starts in the reader's everyday LazyVim, with the plugin installed, and in their own [[lsg/Graph]]. The book's first reader uses LazyVim every day and isn't trying `lsg` out, so the main path has nothing to install twice and nothing to clean up. A practice copy of this documentation graph is optional and comes second, in a collapsed section that says why a reader would choose it.
		- Each lesson opens its steps with where the reader should be and what the screen shows, and a way back when it doesn't match.
		- Each key, command and behaviour says where it comes from: Vim, Neovim, LazyVim or one of its plugins, or logseq-gardener. Standard Vim keys are a prerequisite, and [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) helps a reader learn them.
		- Each keymap the book introduces gets a reason, a mnemonic or, when it has none, an honest note and where the key comes from, so it is easier to recall.
		- Each lesson ends with questions to answer from memory, each with its answer hidden until the reader opens it, because recalling a keymap fixes it better than rereading.
		- Each lesson shows what the screen looks like, and says what to try when it looks different.
		- When a lesson needed a workaround, we changed the plugin instead, so the reader has nothing extra to remember. After the first session, the plugin starts a new journal with a bullet, adds the space after a lone `-` when you type the next character, and keeps blink.cmp's Markdown snippets out of a graph so that Enter starts a block.
	- ## What Comes Next
		- Chapters for finding pages (`<Space>sS`, `<Space>ss`), tasks, renaming and merging pages, and block references, each as a short lesson in the same shape.
		- A skill that guides a learner through the chapters with an AI agent beside Neovim, with the same checks, on any AI engine.
		- The lessons inside Neovim, with `:Tutor lsg`, as [Issue #1197](https://github.com/codekiln/logseq-gardener/issues/1197) proposes. Each step is one action and what the reader sees, and stands on its own, so the lessons can move there.
		- Known rough spots are filed as issues labelled `docs`; each names the steps to reproduce and the smoother behavior.
