tags:: [[Diataxis/Reference]]
see-also:: [[lsg/Ref/Logseq-Compatibility]], [[lsg/Ref/Parity-Tasks]], [[lsg/Ref/Language-Server/Performance]]

- # Journeys
	- A journey is a short piece of real work in Neovim, such as linking a page from today's journal and following the link, written as the steps a person takes. `mise run lsp:journeys <garden>` drives headless Neovim through each journey with the setup from the Neovim guide and reports each step as passed or failed. It samples the page names from the garden's latest journals, so the journey uses names the garden's author writes.
	  id:: a5fc44f0-f6a9-46f5-8bef-540e65dfcae8
	- The task copies the garden to a fresh temporary folder for each journey before it types, so the garden is left unchanged and one journey's edits, such as a rename, don't change the names another journey looks for. `--check` fails when a checked step fails; a step marked "reported, not checked" appears in the report only. `--json` and `--markdown` write the report to files.
	- ## Status
		- | Journey | Status | Run by |
		  | --- | --- | --- |
		  | Link a page I already link to, then follow the link | Passes, run on the encode garden on 2026-12-14 | `mise run lsp:journeys` |
		  | Tag a block with a tag the garden uses, then follow the tag | Passes, run on the encode garden on 2026-12-15 | `mise run lsp:journeys` |
		  | Reference a block with `((`, then follow the reference | Passes, run on the encode garden on 2026-12-15 | `mise run lsp:journeys` |
		  | Write a task in today's journal, then finish it | Passes, run on the encode garden on 2026-12-15 | `mise run lsp:journeys` |
		  | Rename a page from a link, and see its links follow | Passes, run on the encode garden on 2026-12-15 | `mise run lsp:journeys` |
		  | See the pages under a namespace, then go to one | Passes in a page link's hover and in the code lens on the namespace's own page, run on the encode garden on 2026-12-15 | `mise run lsp:journeys` |
		  | Paste a screenshot into today's journal | Passes in `mise run lsp:nvim-check`, with a stand-in `wl-paste` that offers a PNG image. The paste reads no page names, so the fixture garden is enough to check it | `tests/nvim/paste_image.lua` |
	- ## Link a page I already link to, then follow the link
		- For each sampled name, the journey takes these steps:
			- **Open today's journal** with `:LsgJournal`. The buffer must be today's journal file.
			- **The menu shows the page after its first characters.** Type `- [[`, the name's namespace and the first four characters of its last part, such as `- [[GitP/A/Temp` for `GitP/A/Template`. The page must be in the first ten items. This step is reported, not checked, because a short start such as `2026` matches many pages in Logseq too.
			- **The menu shows the page before the name is typed in full.** Keep typing four characters at a time. The page must reach the first ten items before the whole name is typed.
			- **Accepting it writes the link.** Accepting the item must leave `- [[name]]` on the line.
			- **Go to definition opens the page.** The target must be inside the garden, and it must be the page's file when the page has one.
		- The sample takes up to three names of each kind the replay reports: a page with a file, an alias, a journal, a namespace parent, a tag and a page only linked to. A kind the latest journals never link to gets no names.
		- On 2026-12-14 the encode garden passed every checked step for twelve names. Two names needed more than their first characters: `Ableton/Live/Keyshort/Move-Focus-to-the-Arrangement-View` after `Ableton/Live/Keyshort/Move`, among its sibling pages, and the journal `2026-09-24 Thu` after `2026`.
	- ## See the pages under a namespace, then go to one
		- For each sampled namespace, the journey takes these steps:
			- **Open today's journal** with `:LsgJournal`.
			- **Hover on the link shows the Hierarchy.** Write `- [[namespace]]` and hover the link, as [`K`]([[lsg/Keymap/Shift-k]]) does. The hover must end with a `Hierarchy` list.
			- **The Hierarchy lists the first page under it**, in the order Logseq sorts the pages.
			- **The Hierarchy lists a page that only links name**, when the hover's rows include one.
			- **The page's code lens counts the pages under it**, when the namespace has a file. Go to the definition of the link, which opens the namespace's own page, and ask for its code lenses. The first must read, for example, `2 pages under Fruit`, with as many pages as the Hierarchy lists.
			- **The menu after the namespace offers the first page.** Type `- [[namespace/`. The first page under it must be in the first ten items.
			- **Go to definition opens that page.**
		- The sample takes namespaces that the latest journals link, or whose pages they link, and that have pages under them. When the garden sets `:lsg/hierarchy-rows :with-files`, the hover lists only the pages with a file, each by its path below the namespace, so the journey expects the first of those and no page that only links name, and samples only namespaces with a page with a file under them.
		- On 2026-12-15 the encode garden passed every step for six namespaces, one of them with a page that only links name, and the code lens step for the two of them that have a file.
	- ## Write a task in today's journal, then finish it
		- For each sampled task text, the journey takes these steps:
			- **Open today's journal** with `:LsgJournal`.
			- **The menu after /todo offers TODO.** Write `- `, the text and ` /todo`, and ask for completion at the end of the line. The menu must hold the item `TODO`.
			- **Picking it writes TODO at the start of the block.** Applying the item and its additional edits must leave `- TODO` and the text on the line.
			- **:LsgTask writes DOING.** Run `:LsgTask` on the block, with the command from the Neovim guide. The line must read `- DOING` and the text. When the garden tracks time, the block's logbook must hold an open clock line; when `logseq/config.edn` sets `:feature/enable-timetracking? false`, the block must have no clock line.
			- **:LsgTask writes DONE.** Run it again. The line must read `- DONE` and the text, with the clock line closed when the garden tracks time.
			- **:LsgTask on a block without a marker writes the workflow's first marker.** Write `- ` and the text on a new line and run `:LsgTask`. The line must start with `TODO` when the garden sets `:preferred-workflow :todo`, and with `LATER` otherwise.
		- The sample takes up to three texts of the tasks the latest journals write, without their markers, and leaves out texts with a slash. When the journals write no task, it uses one stand-in text.
		- On 2026-12-15 the encode garden, which sets `:preferred-workflow :todo` and turns time tracking off, passed every step for three task texts.
	- ## Rename a page from a link, and see its links follow
		- For each sampled page, the journey takes these steps:
			- **Open today's journal** with `:LsgJournal`, and write `- [[name]]`.
			- **The link leads to the page's file.** Go to definition must open a file.
			- **Renaming it at the link removes the old file.** Run `vim.lsp.buf.rename` with the new name at the link, as [`<leader>cr`]([[lsg/Keymap/Space-cr]]) does, then `:wall`. The page's old file must be gone.
			- **The journal's link holds the new name.**
			- **The new link leads to a file**, other than the old one.
			- **No file links the old name.** No page or journal may write `[[name]]` or `[[name/`, in any letter case.
			- **The files link the new name as often.** The pages and journals must write `[[new name]]` or `[[new name/` at least as often as they wrote the old name before the rename. A tag such as `#name` can become a link, so the count can grow.
		- The sample takes up to three pages with a file that the latest journals link and that the garden links at most fifty times, leaving out a page on the same namespace path as one it took, since that page moves with the other's rename. Each is renamed to its name and ` Renamed`.
		- On 2026-12-15 the encode garden passed every step for three pages, linked 2, 7 and 25 times, among them `Novation/Launchpad/Pro/Mk3`.
	- ## Tag a block with a tag the garden uses, then follow the tag
		- For each sampled tag, the journey takes these steps:
			- **Open today's journal** with `:LsgJournal`.
			- **The menu after # shows the page before a space or the end of its name.** Type `- Note #` and the first four characters of the name, then four more at a time. The page must reach the first ten items before the name's first space, since Logseq's `#` menu closes at a space, or before its end.
			- **Accepting it writes the tag**: `#name`, or `#[[name]]` for a name that can't stand bare, such as one with a space.
			- **Go to definition opens the tag's page**: the page's file when it has one, otherwise the file Logseq would create, inside the garden.
		- The latest journals write few tags, so the sample takes up to three names the whole garden writes after `#` or in a `tags::` value, leaving out journals.
		- On 2026-12-15 the encode garden passed every step for three tags: a page with a file, a page only links name, `Amazon`, and a page only tags name, `Technical`.
	- ## Reference a block with `((`, then follow the reference
		- For each sampled block, the journey takes these steps:
			- **Open today's journal** with `:LsgJournal`.
			- **The menu shows the block after its first three words.** Type `- See ((` and the first three words of the block's text, without its task marker and its `[[ ]]`, `#` and emphasis marks. The block must be in the first ten items. This step is reported, not checked.
			- **The menu shows the block before its text is typed in full.** Type one more word at a time until the block is in the first ten items.
			- **Accepting it writes the reference.** Applying the item must leave `- See ((id))`, with the block's own id when it has one.
			- **The block's file gets its id**, for a block without an id. Run the item's command, as a completion plugin does. The block's file must hold `id::` and the new id under the block.
			- **Hover on the reference shows the block's text.**
			- **Go to definition opens the block**: its file, at the line of the block.
		- The sample takes up to three blocks with an id that the garden references, leaving out an id that two blocks write, and up to three blocks of the latest journals without an id. Each has at least three words of plain text and is no property, code fence, quote, table, macro or block reference.
		- On 2026-12-15 the encode garden passed every step for six blocks. The first run found that the menu left out `[[apt]], [[pacman]], [[snap]], [[Package/Repository]]` after `((apt, pacman, snap,`, which Logseq's `((` menu offers: lsg now matches the typed words without their punctuation.
