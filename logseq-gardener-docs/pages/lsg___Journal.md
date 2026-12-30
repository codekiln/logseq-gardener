tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Graph]], [[lsg/Block]]

- # Journal
	- A journal is the page for one day. Logseq keeps each day's journal as a file in the [[lsg/Graph]]'s `journals/` folder, named for the date, such as `journals/2026_12_18.md`, and shows it under a title in the format the graph's `logseq/config.edn` sets, such as `Dec 18th, 2026`.
	- A journal is written like any page, as a list of [[lsg/Block]]s. A day with nothing written has no file. In LazyVim with logseq-gardener installed, [`\jj`]([[lsg/Keymap/Backslash-jj]]) (logseq-gardener) opens today's journal. Neovim creates the journal's file the first time you save it.
