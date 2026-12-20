tags:: [[Diataxis/Reference]]
see-also:: [[lsg/Ref/Neovim Cheat Sheet]], [[lsg/How To/Edit a Logseq Graph in Neovim]], [[lsg/Ref/Logseq Compatibility]]

- # Logseq Desktop in Neovim
	- This audit lists what a person does to a Logseq graph in Logseq Desktop 0.10.15 and, for each action, how to do it in LazyVim with `lsg`'s Neovim plugin, or that Neovim can't do it yet. Each feature's page links Logseq's source for what Logseq does, names the key or command in Neovim, and gives the plan for each gap: an issue, or a decision not to support it and the reason. The keys assume the setup in [[lsg/How To/Edit a Logseq Graph in Neovim]].
	- ## Features
		- The rows follow how often codekiln's journals use each feature. Over the last 120 journals of [codekiln's public garden](https://codekiln.github.io/logseq-encode-garden/), page links appeared on all 120 days, headings on 112, properties on 32, `collapsed::` on 28, tasks on 20, external links on 17, block ids on 10, tags on 5, embeds on 5 and block references on 4. Priorities, scheduled dates, queries, assets and flashcards appeared on none. Journals, search, the right sidebar and keyboard shortcuts leave no mark in a journal's text, so their rows come before the features no journal used.
		- | Feature | Status | Page |
		  | --- | --- | --- |
		  | Links and pages: link, follow, hover, references, aliases, create, rename and merge | Partly | [[lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages]] |
		  | Outline editing: blocks, indent, move, fold, zoom in, headings | Partly | [[lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing]] |
		  | Properties | Not yet audited | |
		  | Tasks, priorities, and scheduled and deadline dates | Not yet audited | |
		  | External links | Not yet audited | |
		  | Block references and embeds | Not yet audited | |
		  | Tags | Not yet audited | |
		  | Journals | Not yet audited | |
		  | Search | Not yet audited | |
		  | The right sidebar | Not yet audited | |
		  | Keyboard shortcuts | Not yet audited | |
		  | Queries | Not yet audited | |
		  | Assets | Not yet audited | |
		  | Flashcards | Not yet audited | |
		- **Works** means Neovim does what Logseq does. **Partly** means the common action works and the feature's page lists what is missing. **Not yet** means Neovim has no way to do it.
