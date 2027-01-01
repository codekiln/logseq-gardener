tags:: [[Diataxis/Reference]]
see-also:: [[lsg/Ref/Neovim-Cheat-Sheet]], [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], [[lsg/Ref/Logseq-Compatibility]]

- # Logseq Desktop in Neovim
	- Find the Logseq Desktop 0.10.15 feature you use, and this page shows how to do the same thing in LazyVim with `lsg`'s Neovim plugin, or says that Neovim can't do it yet. Each feature's page links Logseq's source for what Logseq does, names the key or command in Neovim, and gives the plan for each gap: an issue, or a decision not to support it and the reason. The keys assume the setup in [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]].
	- ## Features
		- The features codekiln's journals use most come first.
		- **Works** means Neovim does what Logseq does, and the feature's page lists any difference `lsg` keeps on purpose, with the reason. **Partly** means the common action works and the feature's page lists what is missing. **Not yet** means Neovim has no way to do it yet. **Won't do** means `lsg` leaves the feature out on purpose. **Page to come** means nobody has compared the feature yet.
		- On each feature's page, the **Learn it** column links where you learn the Neovim way: a lesson of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], a How To, or [[lsg/Ref/Neovim-Cheat-Sheet]]. For a **Not yet** feature it links the issue for adding the feature, and for a **Won't do** feature it links the decision and gives the reason.
		- | Feature | Status | Page |
		  | --- | --- | --- |
		  | Links and pages: link, follow, hover, references, aliases, create, rename and merge | Partly | [[lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages]] |
		  | Outline editing: blocks, indent, move, fold, zoom in, headings, text formatting, paste | Partly | [[lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing]] |
		  | Properties: write, complete, hide and rename, tags and aliases | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Properties]] |
		  | Tasks: markers, time tracking, priorities, and scheduled and deadline dates | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Tasks]] |
		  | External links: open, write and paste links to web pages and files | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/External-Links]] |
		  | Block references and embeds: copy, search, follow, preview, count, replace, and embed blocks and pages | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Block-References-and-Embeds]] |
		  | Tags: write, complete, follow and rename tags, and list the blocks and pages that have a tag | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Tags]] |
		  | Journals: open today's journal, read recent journals one after another, step between days, link dates, journal formats and templates | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Journals]] |
		  | Search: find pages by name, search text across the garden, in one page, in one namespace or in a range of journals | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Search]] |
		  | The right sidebar: open a page, block or search result beside the page, and the Contents, Help and Page graph panels | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Right-Sidebar]] |
		  | Keyboard shortcuts: find and change keys, go to a page such as All pages, switch what the window shows, and act on the page's file or the graph | Partly | [[lsg/Ref/Logseq-Desktop-in-Neovim/Keyboard-Shortcuts]] |
		  | Queries: write a simple or advanced query, see its results, the table view and the query builder, and the queries below today's journal | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Queries]] |
		  | Assets: paste an image, show, open and link a file, add any file, open a PDF highlight, and read a PDF | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Assets]] |
		  | Flashcards: choose a deck, review and schedule cards, clozes | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Flashcards]] |
		  | Help: open the handbook and the documentation, and look up a key | Works | [[lsg/Ref/Logseq-Desktop-in-Neovim/Help]] |
