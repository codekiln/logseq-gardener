tags:: [[Diataxis/Reference]]
see-also:: [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]], [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]

- # Neovim Cheat Sheet
	- ## Overview
		- Keep this page open beside Neovim while you learn to tend a Logseq garden with `lsg lsp`. Each table lists a task, the key or command in LazyVim, and the Logseq action it stands in for.
		- The keys assume LazyVim with `lsg`'s Neovim plugin installed as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] shows, `<Space>` as the leader key and `\` as the local leader. The keys under `\` belong to the plugin and work only in a Logseq graph buffer. To list every keymap the plugin adds, press [`<Space>sk`]([[lsg/Keymap/Space-sk]]) in a Logseq graph buffer and type `logseq`: each one's description starts with Logseq.
		- The cursor's position decides what a key acts on. On a `[[link]]`, `#tag`, `((block reference))`, `{{embed}}`, journal date or page name in a property such as `tags::`, a key acts on the page or block it names. In plain text, it acts on the page you are in.
	- ## Check the server
		- | Task | LazyVim | Notes |
		  | --- | --- | --- |
		  | See which servers attached | `<Space>cl` | Look for `logseq_gardener` with your garden folder as its root. Type `logseq` to filter the list and `Esc` closes the window. `:Lsg status` below gives a shorter answer. |
		  | Full health report | `:checkhealth lsg` | Neovim, `lsg`'s version, the garden and the client. Each warning gives its fix. |
		  | What the server read | `:Lsg status` | The garden, its pages and journals, and the server's version. |
		  | Open the LazyVim Logseq book | `:Lsg tutorial`, or `:Lsg tutorial 05` for a lesson | Works in any buffer. `:vertical Lsg tutorial 05` opens the lesson on the right. The book opens from a copy in Neovim's data folder, so `:Lazy update` still works, and folds and notes stay except on lines a new release changes. |
		  | Look up a key, command or option | `:help lsg`, or a tag such as `:help lsg-\jj` or `:help :Lsg-page` | Works in any buffer. `:help lsg-keys` lists every key with its name in the `keys` option. |
		  | Read the server's log | `:lua vim.cmd.edit(vim.lsp.log.get_filename())` | |
		- When nothing attaches, the file is not under a folder that holds `logseq/config.edn`. Quit, `cd` into the garden and open the page again.
	- ## Move between pages
		- | Task | LazyVim | In Logseq |
		  | --- | --- | --- |
		  | Read a page or block in a hover window | [`K`]([[lsg/Keymap/Shift-k]]) | Hover a link |
		  | Open the page or block | [`gd`]([[lsg/Keymap/gd]]), or click the link | Click a link |
		  | Open the page or block in a split beside this one | [`\s`]([[lsg/Keymap/Backslash-s]]), or Shift-click the link | Shift-click a link |
		  | Move to the next or previous link and select it | [`]r`]([[lsg/Keymap/RightBracket-r]]), [`[r`]([[lsg/Keymap/LeftBracket-r]]) | Click a link |
		  | Go back | [`Ctrl-o`]([[lsg/Keymap/Ctrl-o]]) | Back button |
		  | Go forward | [`Ctrl-i`]([[lsg/Keymap/Ctrl-i]]) | Forward button |
		  | List every place that names it | [`gr`]([[lsg/Keymap/gr]]) | Linked references |
		  | Jump to the next or previous mention in this page | `]]` and `[[` | |
		  | List the places that reference a block, with the cursor on the block's first line | `<Space>cc`, c for code lens | Click the count at a block's right |
		  | Find a page or journal by part of its name | [`<Space>sS`]([[lsg/Keymap/Space-s-Shift-s]]) | Search |
		  | List this page's blocks as a tree | [`<Space>ss`]([[lsg/Keymap/Space-ss]]) | |
		  | Open a Markdown link or a URL in your browser | [`gx`]([[lsg/Keymap/gx]]) | Click the link |
		  | Open the YouTube video of a `{{youtube-timestamp}}` at its time | [`gx`]([[lsg/Keymap/gx]]) | Click the timestamp |
		  | Open a file in `assets/` that a link or image names, or another file that a relative link names, such as `../notes/plan.txt` | [`gx`]([[lsg/Keymap/gx]]) | Click the link |
		  | Open a PDF highlight, or a reference to one, at its page in the PDF | [`gx`]([[lsg/Keymap/gx]]) | Click the highlight |
		  | See a linked image in the page | Drawn under the link in a terminal that draws images; `images = false` turns it off | Shown in place of the link |
		  | Resize a linked image | [`\+`]([[lsg/Keymap/Backslash-Plus]]) and [`\-`]([[lsg/Keymap/Backslash-Minus]]) grow and shrink it, [`\=`]([[lsg/Keymap/Backslash-Equals]]) shows it at its own size | Drag the image's edge |
		  | Open or create a page by its name | [`\p`]([[lsg/Keymap/Backslash-p]]) | Search, then Create |
		  | Open or create a page in this page's namespace | [`\P`]([[lsg/Keymap/Backslash-Shift-p]]) | |
		  | Pick this page's parent or a page under it | [`\h`]([[lsg/Keymap/Backslash-h]]), h for hierarchy | Hierarchy |
		  | Pick a page this page links to or a page that links to it | [`\g`]([[lsg/Keymap/Backslash-g]]), g for graph, and [`\G`]([[lsg/Keymap/Backslash-Shift-g]]) to add journals | Page graph in the right sidebar |
		  | Open a page you opened recently, by its title | [`\R`]([[lsg/Keymap/Backslash-Shift-r]]), R for recent | Recent in the left sidebar, and `mod+k` with nothing typed |
		  | Open a favorite page, or add this page to the favorites or remove it | [`\F`]([[lsg/Keymap/Backslash-Shift-f]]), F for favorites; Enter on the first row adds or removes the page | Favorites in the left sidebar, and `mod+shift+f` |
		  | Delete this page | [`\D`]([[lsg/Keymap/Backslash-Shift-d]]), D for delete; it asks first, and the file moves to `logseq/.recycle/` | Delete page in the page menu |
		  | Copy this page's full name | [`\yp`]([[lsg/Keymap/Backslash-yp]]), yank page | |
		  | Copy the full path of this page's file | [`\yf`]([[lsg/Keymap/Backslash-yf]]), yank file | Copy file path, a command with no key |
		  | Open this page's file in the app your system uses for it | [`\o`]([[lsg/Keymap/Backslash-o]]), o for open | `mod+d mod+a` |
		  | Show this page's file in its folder | [`\O`]([[lsg/Keymap/Backslash-Shift-o]]), the bigger open | `mod+d mod+i` |
		  | Turn the page's name on the window's top line off or on | [`<Space>uB`]([[lsg/Keymap/Space-u-Shift-b]]), B for breadcrumb | Page title |
		  | Draw an empty line between blocks, or remove it | [`<Space>uW`]([[lsg/Keymap/Space-u-Shift-w]]), W for whitespace | The space Logseq draws between blocks |
		  | Hide the bullets so the page reads as prose, or show them | [`<Space>uO`]([[lsg/Keymap/Space-u-Shift-o]]), O for outline | Document mode, `t d` |
		  | Keep the live view's page and scroll position while you switch pages and move the cursor in Neovim, or let it follow again | [`<Space>uV`]([[lsg/Keymap/Space-u-Shift-v]]), V as in [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) | Logseq's main view, which always shows the page you edit |
		  | Hide the brackets around page links, or show them | [`<Space>u[`]([[lsg/Keymap/Space-u-LeftBracket]]), `[` for the brackets | Show brackets, `mod+c mod+b` |
		  | Hide or show the block or page under each embed | [`<Space>uM`]([[lsg/Keymap/Space-u-Shift-m]]), M for macro | |
		  | Hide or show the results under each query | [`<Space>uQ`]([[lsg/Keymap/Space-u-Shift-q]]), Q for query | |
		  | Open one of a query's results at its block | [Enter]([[lsg/Keymap/Enter]]) on the query's line | Click the result |
		  | Edit a query's results, and save each to its page | [`\qe`]([[lsg/Keymap/Backslash-qe]]), query edit | Click the result and type |
		  | Show a query's results as a table, or as a list again | [`\qt`]([[lsg/Keymap/Backslash-qt]]), query table | The switch beside the query's count |
		  | Sort a query's table by a column | [`\qs`]([[lsg/Keymap/Backslash-qs]]), query sort | Click the column's title |
		  | Show or hide a column of a query's table | [`\qp`]([[lsg/Keymap/Backslash-qp]]), query properties | The query's settings |
		  | Show file paths, or page names again, in the rows of pickers and the quickfix list | [`<Space>uR`]([[lsg/Keymap/Space-u-Shift-r]]), R for rows | Page names in Linked References |
		  | Read and edit this page's linked references, each block with its children | [`\L`]([[lsg/Keymap/Backslash-Shift-l]]), L for linked; `:w` saves each block to its page | Linked References below the page |
		  | List this page's unlinked references | [`\u`]([[lsg/Keymap/Backslash-u]]), then [`]q`]([[lsg/Keymap/RightBracket-q]]) and [`[q`]([[lsg/Keymap/LeftBracket-q]]) | Unlinked references |
		  | Split the window, to open another page beside this one | `Ctrl-w v`, v for vertical | Right sidebar |
		  | Close the split the cursor is in, or every split but this one | `Ctrl-w c`, c for close, or `Ctrl-w o`, o for only | Close a sidebar panel |
		  | Open a picker's choice in a split to the right, or below | `Ctrl-v`, v for vertical, or `Ctrl-s`, s for split, in the picker | Shift-Enter in search |
		  | View this page in a browser, as the published site shows it | [`\v`]([[lsg/Keymap/Backslash-v]]) | |
		  | View this page live in a browser as you type, and edit a block's text there | [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) | The page as Logseq draws it while you edit |
		- [`gd`]([[lsg/Keymap/gd]]) on a link to a page with no file opens a new buffer at the path Logseq would create. The file appears when you save it.
		- [`gr`]([[lsg/Keymap/gr]]) on a journal also lists the tasks scheduled or due that day. On a `{{query …}}` it lists the blocks the query matches.
	- ## Search text
		- | Task | LazyVim | In Logseq |
		  | --- | --- | --- |
		  | Search every block for text, each shown under its page and parent blocks | [`\k`]([[lsg/Keymap/Backslash-k]]), `:Lsg blocks` | Search (`mod+k`), then Blocks |
		  | Search every page and journal for text, line by line | `<Space>/` | |
		  | Search this page for text | `/` | Search, then Current page |
		  | Search this page and every page under it | [`\/`]([[lsg/Keymap/Backslash-Slash]]) | |
		  | Search the namespace one or two levels up | `1\/`, `2\/` | |
		  | Search a namespace by its name | `:Lsg search tuicr` | |
		  | Search this journal's month, its year, or every journal | [`\/`]([[lsg/Keymap/Backslash-Slash]]), `1\/`, `2\/` on a journal | |
		  | Search the journals of a month, a year or a span of dates | `:Lsg search 2026-12`, `:Lsg search 2026-11..2026-12` | |
		- [`\/`]([[lsg/Keymap/Backslash-Slash]]) searches the file of every page in this page's [[lsg/Namespace]]: the page itself and every page under it, including a page whose file name differs from its title and the pages under a parent that has no file. To remember [`\/`]([[lsg/Keymap/Backslash-Slash]]): `/` starts a search in Vim, and `/` joins the parts of a namespaced name.
	- ## Open journals
		- | Task | LazyVim | In Logseq |
		  | --- | --- | --- |
		  | Open today's journal | [`\jj`]([[lsg/Keymap/Backslash-jj]]) | Journals |
		  | Start in your graph | `nvim` with no file in the graph's folder, then `t` today's journal, `h` the home page, `a` all pages, `F` flashcards, `b` the book, or a number for a recent page | Logseq opens a graph on its home page, Journals unless `:default-home` names a page |
		  | Open tomorrow's or yesterday's journal | [`\jt`]([[lsg/Keymap/Backslash-jt]]), [`\jy`]([[lsg/Keymap/Backslash-jy]]) | |
		  | Open a date's journal | `:Lsg journal 2026-01-04` | |
		  | Read and write today's journal and the ones before it, one after another | [`\ja`]([[lsg/Keymap/Backslash-ja]]), `:Lsg journals` | Journals |
		  | Open the graph's home page, with its sidebar pages on the right | [`\~`]([[lsg/Keymap/Backslash-Tilde]]), `:Lsg home` | `g h` |
		  | List the tasks scheduled or due in the coming days | [`\js`]([[lsg/Keymap/Backslash-js]]), `:Lsg scheduled` | "SCHEDULED AND DEADLINE" on today's journal |
		  | List the results of the queries below today's journal, NOW and NEXT in a new graph | [`\jn`]([[lsg/Keymap/Backslash-jn]]), `:Lsg now` | The `:default-queries` below today's journal |
		  | Next or previous day | [`]j`]([[lsg/Keymap/RightBracket-j]]) and [`[j`]([[lsg/Keymap/LeftBracket-j]]) | `g n` and `g p` |
	- ## Type links and blocks
		- Type the trigger and pick from the completion menu.
		- | You type | The menu offers | In Logseq |
		  | --- | --- | --- |
		  | [`[[`]([[lsg/Keymap/LeftBracket-LeftBracket]]) | Pages, aliases and journals. `[[tod`, `[[tom` and `[[yes` give today, tomorrow and yesterday. | `[[` |
		  | `#` | The same names. A name with a space becomes `#[[multi word]]`. | `#` |
		  | `((` | Blocks, matched by words from any of their lines. A block without an `id::` gets one. | `((` |
		  | `key::` | Values already written for that key. | |
		  | `](../assets/` | Files in `assets/`. | Upload an asset |
		  | `SCHEDULED: <` or `DEADLINE: <` on the line under a block | Today and the days after it. | Date picker |
		  | `<` at the start of a block | `Query`, `Src`, `Quote`, `Note` and the other block commands. | `<` |
		  | `/` at the start of a block or after a space | `Today`, `Link`, `TODO`, `DONE`, `A`, `Scheduled`, `Number list`, `Code block`, templates and the other `/` commands. | `/` |
		- To turn text into a Markdown link, select it with `v` and press [`\l`]([[lsg/Keymap/Backslash-l]]), l for link, as Logseq's `mod+l`. The text becomes `[text]()` and you type the URL between the parentheses. A selected URL becomes `[](url)` and you type the label. `:Lsg link` with nothing selected writes `[]()`. In the `/` menu, `Link` writes `[]()` and `Image link` writes `![]()`, as Logseq's `/Link` and `/Image link` do: type the URL, press [`Tab`]([[lsg/Keymap/Tab]]) and type the label. With a URL on the clipboard, select the text and press [`p`]([[lsg/Keymap/p]]) or [`P`]([[lsg/Keymap/Shift-p]]), or use the terminal's paste, to write `[text](url)` in one step, as pasting over selected text does in Logseq. Putting text over a selected URL makes the text its label. With nothing selected, [`p`]([[lsg/Keymap/p]]), [`P`]([[lsg/Keymap/Shift-p]]) or the terminal's paste of a video URL writes `{{video url}}`, and of a Twitter or X URL `{{twitter url}}`, so Logseq plays the video or shows the tweet.
	- ## Change the garden
		- | Task | LazyVim | In Logseq |
		  | --- | --- | --- |
		  | Rename a page or tag, with its links, namespace children and file | [`<Space>cr`]([[lsg/Keymap/Space-cr]]) | Rename page |
		  | Merge two pages | [`<Space>cr`]([[lsg/Keymap/Space-cr]]), then type the other page's title | Rename to an existing title |
		  | Rename a property key on every line that writes it | [`<Space>cr`]([[lsg/Keymap/Space-cr]]) on the key | |
		  | Write every changed buffer | `:wall` | Saves on its own |
		  | Create the file of a linked page | `<Space>ca`, then `Create the page …` | Click a link to a new page |
		  | Move a block's children to a page of their own | `<Space>ca`, then `Turn into the page …` | |
		  | Fix a scheduled date's weekday | `<Space>ca` on the weekday | |
		  | Copy a reference to the block under the cursor, or to each selected block | [`\yr`]([[lsg/Keymap/Backslash-yr]]) | Copy block ref, Copy block refs |
		  | Copy an embed of the block under the cursor, or of each selected block | [`\ye`]([[lsg/Keymap/Backslash-ye]]) | Copy block embed, Copy block embeds |
		  | Copy the references of a block and its children | `vaO\yr` | Select the block, then Copy block refs |
		  | Replace the block reference under the cursor with the block's text | [`\rt`]([[lsg/Keymap/Backslash-rt]]) | `Ctrl-Shift-r`, or Replace with text |
		  | Replace the block reference under the cursor with an embed | [`\re`]([[lsg/Keymap/Backslash-re]]) | Replace with embed |
		  | Move a block, or each block of a selection, to its next task state | [`\t`]([[lsg/Keymap/Backslash-t]]) | `Ctrl-Enter` |
		  | Mark a task done, or open a done task again; a repeating task moves to its next date | [`\d`]([[lsg/Keymap/Backslash-d]]) | A click on the checkbox |
		  | Put a started task back to `TODO` or `LATER`, or start it again | [`\T`]([[lsg/Keymap/Backslash-Shift-t]]) | A click on the switch beside the marker |
		  | Set a block's priority | [`\a`]([[lsg/Keymap/Backslash-a]]), [`\b`]([[lsg/Keymap/Backslash-b]]), [`\c`]([[lsg/Keymap/Backslash-c]]) | `/A` |
		  | Set a block's heading, or each selected block's | [`\H`]([[lsg/Keymap/Backslash-Shift-h]]), or `2\H` for heading 2 | The bullet's heading menu |
		  | Number a block, or each selected block, or take the numbers away | [`\n`]([[lsg/Keymap/Backslash-n]]) | `t n` |
		  | Paste the clipboard's image into `assets/` with a link | [`\i`]([[lsg/Keymap/Backslash-i]]) | `Ctrl-v` |
		  | Add any file to `assets/` with a link | [`\U`]([[lsg/Keymap/Backslash-Shift-u]]) and a path, or drop the file on the terminal in Normal mode | `/Upload an asset`, or drop the file on a block |
		  | Bold, italicize, highlight or strike through the selected text, or take the markers off | [`\fb`]([[lsg/Keymap/Backslash-fb]]), [`\fi`]([[lsg/Keymap/Backslash-fi]]), [`\fh`]([[lsg/Keymap/Backslash-fh]]), [`\fs`]([[lsg/Keymap/Backslash-fs]]) in Visual mode | `Mod-b`, `Mod-i`, `Mod-Shift-h`, `Mod-Shift-s` |
		  | Undo the last change in this buffer | `u` | `Ctrl-z` |
		- A rename writes the renamed files at once and leaves the other changed files unsaved, so run `:wall` after it. A merge deletes a file that `u` cannot bring back; commit the garden before you merge.
	- ## Edit the outline
		- | Task | LazyVim | In Logseq |
		  | --- | --- | --- |
		  | Start a new block | [`o`]([[lsg/Keymap/o]]), or Enter in insert mode | Enter |
		  | Add a line to the current block | [`Shift-Enter`]([[lsg/Keymap/Shift-Enter]]) in insert mode, or [`Alt-Enter`]([[lsg/Keymap/Alt-Enter]]) | Shift+Enter |
		  | Indent or outdent a block with its children | [`Tab`]([[lsg/Keymap/Tab]]), [`Shift-Tab`]([[lsg/Keymap/Shift-Tab]]) in insert mode | `Tab`, `Shift-Tab` |
		  | Move a block with its children down or up | [`Alt-j`]([[lsg/Keymap/Alt-j]]), [`Alt-k`]([[lsg/Keymap/Alt-k]]) | `Mod-Shift-Down`, `Mod-Shift-Up` |
		  | Move a block with its children, or the selected blocks, to the end of another page | [`\m`]([[lsg/Keymap/Backslash-m]]) (move), then the page name and Enter; `:wall` saves both pages | Drag the bullet onto a block of the other page |
		  | Delete, copy or select a block with its children | `daO`, `yaO`, `vaO`, O for outline | `Esc`, then `Backspace`, `Mod-c` or `Shift-Up` |
		  | Delete, copy or select a block without its children | `diO`, `yiO`, `viO` | |
		  | Line up a table's columns | Save with `:w`, or `<Space>cf` | |
		  | Turn lining up tables on save off or on | [`<Space>uP`]([[lsg/Keymap/Space-u-Shift-p]]), P for page | |
		- Saving a page lines up the columns of each Markdown table and leaves every other line as you wrote it, tabs included. Logseq saves a table as you typed it, so this is a LazyVim addition. Outside Neovim, `lsg fmt` lines up the tables of a whole garden, and `lsg fmt --check` lists the ones that need it, for a pre-commit hook or CI.
	- ## Fold the outline
		- | Task | LazyVim | In Logseq |
		  | --- | --- | --- |
		  | Close, open or toggle the block under the cursor | [`zc`]([[lsg/Keymap/zc]]), [`zo`]([[lsg/Keymap/zo]]), [`za`]([[lsg/Keymap/za]]), or click the line number | Click the bullet's arrow |
		  | Close or open every block | [`zM`]([[lsg/Keymap/z-Shift-m]]), [`zR`]([[lsg/Keymap/z-Shift-r]]) | `t o` |
		  | Show only the block under the cursor and its children | [`\z`]([[lsg/Keymap/Backslash-z]]) (zoom) | Click the bullet, or `Alt+Right` |
		  | Zoom out to the parent block, or to the whole page | [`\Z`]([[lsg/Keymap/Backslash-Shift-z]]) | `Alt+Left` |
		- A fold key or a click writes `collapsed:: true` on a block with children that it closes, and removes it from one it opens, so Logseq shows the same folds after you save.
		- A zoom hides the lines above and below the block in folds, and the fold above shows the page and the block's parents, as Logseq's breadcrumb does. Edits go straight to the page, and the zoom belongs to the window, so a split can show the whole page beside it.
	- ## Review flashcards
		- | Task | LazyVim | In Logseq |
		  | --- | --- | --- |
		  | Write a deck or a cloze | `/cards`, `/cloze` | `/Cards`, `/Cloze` |
		  | Review the deck under the cursor, or pick a deck, and review its due cards | [`\f`]([[lsg/Keymap/Backslash-f]]) | `g f`, or a click on the deck |
		  | Review one deck, or every card | `:Lsg cards [[deck]]`, `:Lsg cards All` | Switch to |
		  | Show the answer, then the clozes | `s` | `s` |
		  | Score Forgotten, Took a while, Remembered | `f`, `t`, `r` | `f`, `t`, `r` |
		  | Preview every card of the deck, due or not, and go to the next one | `P`, then `n` | Toggle preview mode, then `n` |
		  | Reset a card's schedule in a preview | `R` | Reset |
		  | Shuffle the cards still to come | `S` | Toggle random mode |
		  | Close the review | `q` | `Esc` |
		- Each score writes the same `card-*` lines Logseq writes. [[lsg/How-To/Review-Flashcards-in-Neovim]] shows how to check them.
	- ## Play a podcast episode
		- | Task | LazyVim | In Logseq |
		  | --- | --- | --- |
		  | Play the recording from the timestamp under the cursor, or from the chapter above it | [`\e`]([[lsg/Keymap/Backslash-e]]), `:Lsg episode` | Press play in the audio embed and drag to the time |
		  | Pause or resume, and close the player | `:Lsg episode pause`, `:Lsg episode stop` | The audio embed's controls |
		- The keys need a garden that turns on the `podcast-episode` plugin. They play in mpv; without it, a recording URL opens in the browser at the time, and a file on disk doesn't play. [[lsg/Ref/First-Party-Plugins]] says which recordings it finds.
	- ## Find problems
		- | Task | LazyVim | Notes |
		  | --- | --- | --- |
		  | Next or previous problem in this page | `]d` and `[d` | A broken block reference, a repeated `id::`, a missing asset or a wrong weekday. |
		  | Show the problem under the cursor | `<Space>cd` | |
		  | List the problems in every open page | `<Space>xx` | |
		  | Turn the text of block references on or off | `<Space>uh` | The grey text is an inlay hint, not part of the file. With it off, each reference shows its id. |
		- A page of a Logseq graph shows `lsg lsp`'s problems only: the plugin keeps Marksman and markdownlint out, so a link to a page with no file gets no mark, because linking a page is how Logseq creates it.
