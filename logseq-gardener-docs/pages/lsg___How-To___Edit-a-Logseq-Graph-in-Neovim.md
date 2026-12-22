tags:: [[Diataxis/How-To]]
see-also:: [[lsg/Ref/Command-Line]], [[lsg/Ref/Language-Server/Performance]], [[lsg/How-To/Look-Up-a-Page-File]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # How To Edit a Logseq Graph in Neovim
	- ## Overview
		- `lsg lsp` is a language server for Logseq graphs, and `lsg`'s Neovim plugin starts it when you open a page or journal, and the server reads the whole graph so it can tell the editor where each page link, tag, block reference and property leads.
		- With the server attached you can complete page links, tags, block references, properties, the names of asset files, scheduled and deadline dates, Logseq's block commands such as `<query` and its `/` commands such as `/today` as you type, jump from a link to its page or block, list every place that links to a page or a block and the tasks scheduled or due on a journal's day, list the blocks a `{{query …}}` or a `#+BEGIN_QUERY` block matches, see the pages a `{{namespace …}}` lists, read a page or block in a hover window, and open the YouTube video of a `{{youtube-timestamp}}` at its time. You can rename a page or tag and have every link, namespace child and file name follow, merge two pages by renaming one to the other's title, and rename a property key on every line that writes it. You can fold a block with its children, open a page with the blocks Logseq shows collapsed already folded, list a page's blocks and find any page by part of its name. You can link and open the journal of today, tomorrow or yesterday by that word, open or create a page by its name, copy a reference to the block under the cursor, create the file of a page from a link to it, turn a block into a page and move a block to its next task state. The server reports broken block references and repeated block ids as diagnostics, and keeps its index of the graph current while you edit.
	- ## Prerequisites
		- Neovim 0.12 or later.
		- `lsg` on your `PATH`, installed as [[lsg/How-To/Install-with-mise]] shows.
		- A Logseq graph: a folder that holds `logseq/config.edn`.
	- ## Steps
		- ### 1. Install the plugin
			- `lsg`'s Neovim plugin starts the server in a graph, adds the `:Lsg` command and its keys, and sets up folding, inlay hints, code lenses and Logseq's outline editing. With lazy.nvim, which LazyVim uses, add a plugin file such as `lua/plugins/logseq-gardener.lua`:
				- ```lua
				  return {
				    { "codekiln/logseq-gardener", version = "*", opts = {} },
				  }
				  ```
			- `version = "*"` installs the latest release, the same release as the `lsg` that mise installs. `opts = {}` turns the plugin on with its defaults.
			- Without lazy.nvim, Neovim's own plugin manager installs it with two lines in `init.lua`:
				- ```lua
				  vim.pack.add({ { src = "https://github.com/codekiln/logseq-gardener", version = vim.version.range("*") } })
				  require("lsg").setup()
				  ```
			- The plugin starts the server only for a Markdown buffer inside a folder that holds `logseq/config.edn`, and passes that folder to the server as the graph. Markdown files anywhere else keep the servers you already use.
		- ### 2. Check that the server attached
			- Open a page of your graph and run `:checkhealth lsg`. The report shows your Neovim version, the version of `lsg`, whether the buffer is in a graph and whether the server attached. When `lsg` is older than the plugin, the report says so; update `lsg` with mise. The report also warns when your local leader is the same key as your leader, or when Marksman runs in a page of your Logseq graph, and each warning gives the line to add to your config.
			- `:Lsg status` shows the graph the server read, how many pages and journals it holds, and the server's version.
		- ### 3. Learn the keys
			- In a Logseq graph buffer the plugin adds these keys. `\` is LazyVim's local leader, the key Vim keeps for keys that belong to one kind of file; with another `maplocalleader`, press that key in place of `\`. which-key shows the keys under `\` as the `logseq` group. If you set `maplocalleader` to Space, the same key as LazyVim's leader, the plugin's keys share their first key with LazyVim's Space menus: `\c` becomes `<Space>c`, beside the code menu. `:checkhealth lsg` warns about this and gives the line that puts `\` back.
				- | Key | What it does | Remember it as |
				  | --- | --- | --- |
				  | `\jj` | Open today's journal | **j**ournal, **j**ust today |
				  | `\jt`, `\jy` | Open tomorrow's or yesterday's journal | **j**ournal **t**omorrow, **y**esterday |
				  | `]j`, `[j` | Open the next or previous day's journal | `]` and `[` are next and previous, as in `]d` |
				  | `\p` | Open or create a page by its name | **p**age |
				  | `\P` | Open or create a page beside this one | **P**age, in this page's namespace |
				  | `\h` | Pick a page under this page | **h**ierarchy |
				  | `\u` | List this page's unlinked references | **u**nlinked |
				  | `\yr`, `\ye` | Copy a reference to the block, or an embed | **y**ank, as Vim calls copying: **r**eference, **e**mbed |
				  | `\yl` | Copy the link under the cursor as a reference | **y**ank **l**ink |
				  | `\l` | Show what you can do with the link under the cursor | **l**ink |
				  | `\t` | Move the block to its next task state | **t**ask |
				  | `\a`, `\b`, `\c` | Set the block's priority | the priority's letter |
				  | `\i` | Paste the clipboard's image into `assets/` with a link | **i**mage |
				  | `\v` | View this page in a browser, as the published site shows it | **v**iew |
			- `\t`, `\a`, `\b` and `\c` also work on a visual selection, for every block it touches.
			- In a Logseq graph buffer the plugin also adds Logseq's outline keys. `o` and Enter start a new block. `Shift-Enter` in insert mode adds a line to the block you are typing in, lined up with its text, as Logseq's Shift+Enter does. Neovim can tell `Shift-Enter` from Enter only when the terminal reports it, which kitty, WezTerm and Ghostty do and tmux does when you set `extended-keys on`; where it cannot, use `Alt-Enter`, which does the same. `Tab` and `Shift-Tab` indent and outdent a block with its children, as in Logseq: in insert mode they move the block you are typing in, in normal mode the block under the cursor, and in visual mode every block you selected. `Alt-j` and `Alt-k` move the block with its children down and up. `gq` wraps a long block and keeps the wrapped lines in the block.
				- In normal mode, `2 Tab` moves the block two levels, `u` undoes the move, and `.` repeats it on another block. `>>` and `<<` still shift one line, for a line in a code block or a property.
				- `Ctrl-o` and `Ctrl-i` still walk back and forward through the places you jumped to, as long as your terminal sends `Ctrl-i` as a key of its own. Ghostty and kitty do. Inside tmux, also add `set -g extended-keys on` to `tmux.conf`. In a terminal that sends `Ctrl-i` and `Tab` as the same key, `Ctrl-i` indents the block, as `Tab` does. On the page's properties, above the first block, `Tab` jumps forward in every terminal.
			- Each key runs a subcommand of `:Lsg`. `:Lsg <Tab>` lists them, so you can find one without this page:
				- | Command | What it does |
				  | --- | --- |
				  | `:Lsg journal [day]` | Open the journal of `today`, `tomorrow`, `yesterday`, `next`, `previous` or a date |
				  | `:Lsg page [name]` | Open or create a page by its name |
				  | `:Lsg hierarchy` | Pick a page under this page |
				  | `:Lsg unlinked` | List this page's unlinked references in the quickfix list |
				  | `:Lsg ref`, `:Lsg embed` | Copy a reference to the block, or an embed |
				  | `:Lsg task` | Move the block, or each block of a range, to its next task state |
				  | `:Lsg priority A` | Set the priority of the block, or of each block of a range |
				  | `:Lsg image` | Paste the clipboard's image into `assets/` and link it after the cursor |
				  | `:Lsg preview` | Open this page in a browser, rendered as `lsg publish` renders it; see [[lsg/How-To/Preview-a-Page-in-a-Browser]] |
				  | `:Lsg status` | Show the graph the server read and the server's version |
			- LazyVim's own LSP keys, such as `gd`, `gr`, `K` and `<leader>cr`, work in a graph as in any other language. The steps below say what each one does on a Logseq page.
		- ### 4. Change the defaults
			- The defaults suit LazyVim, and you can change any of them in `opts`. A key set to `false` stays unset, and an option set to `false` stays off even where LazyVim would turn the feature on:
				- ```lua
				  return {
				    {
				      "codekiln/logseq-gardener",
				      version = "*",
				      opts = {
				        keys = { journal_today = "<localleader>d", task = false },
				        inlay_hints = false,
				      },
				    },
				  }
				  ```
			- The keys take the names `journal_today`, `journal_tomorrow`, `journal_yesterday`, `journal_next`, `journal_previous`, `page`, `page_beside`, `hierarchy`, `unlinked`, `ref`, `embed`, `copy_link`, `link_menu`, `link_click`, `link_split`, `link_shift_click`, `link_inside`, `link_around`, `task`, `priority_a`, `priority_b`, `priority_c`, `image`, `preview`, `toggle_strikethrough`, `toggle_highlight`, `toggle_format` and `toggle_codelens`. These options are on unless you turn them off:
				- `fold`: fold by block, close the blocks that write `collapsed:: true` when a page opens, and write or remove that line when a fold key closes or opens a block;
				- `inlay_hints`: show a referenced block's text after the reference;
				- `codelens`: show the count of pages under a namespace page on its first line;
				- `highlight`: give highlighted text, `^^text^^` or `==text==`, Logseq's yellow background;
				- `strikethrough`: draw a line through the first line of a `DONE`, `CANCELED` or `CANCELLED` block, as Logseq does. Set it to `false` if the line makes finished tasks hard to read. `false` reaches every Markdown file you open, inside a graph or not. Code files keep the line Neovim draws through a deprecated function;
				- `keep_format`: save a Logseq page without LazyVim's Markdown formatters, so your tabs and bullets stay as Logseq writes them, and make `<leader>cf` format the page with `lsg lsp` alone;
				- `format`: line up the columns of each Markdown table when you save a page, and leave every other line as written. It works even when your config sets `vim.b.autoformat = false` for Markdown;
				- `editing`: Logseq's outline keys;
				- `hide_path_source`: turn off blink.cmp's file path completion in a graph, where the server completes links to asset files;
				- `hide_snippets_source`: turn off blink.cmp's snippets in a graph, where LazyVim's Markdown snippets, such as `strikethrough` for the word `thought`, would take the Enter that starts a new block;
				- `hide_word_sources`: turn off blink.cmp's Buffer source in a graph, and any ripgrep, dictionary or spelling source you add, so the menu lists only pages, tags and properties, as Logseq's does. Without it, a word from a file open beside the page can take the Enter that starts a new block.
				- `exclude_markdown_tools`: keep Marksman and LazyVim's markdownlint linter out of a Logseq graph, a folder that holds `logseq/config.edn`, where they report Logseq's own Markdown as errors. Markdown files outside a Logseq graph, such as an Obsidian vault, keep both.
			- Turn the line through finished tasks, Logseq's highlights and the page counts on namespace pages off and on while you work, the way LazyVim's `<leader>u` keys turn spelling or wrapping off and on. In a Logseq graph buffer, `<leader>uX` turns the line through finished tasks off and on, `<leader>uH` does the same for Logseq's highlights, and `<leader>uP`, P for page, turns lining up tables on save off and on. The page counts have no key until you set `toggle_codelens` in `keys`. With snacks.nvim, which LazyVim installs, which-key shows whether each switch is on.
				- snacks.nvim names these switches `lsg_strikethrough`, `lsg_highlight`, `lsg_format` and `lsg_codelens`. Zen mode, `<leader>uz` in LazyVim, sets each switch you list in its `toggles` table while Zen is open, and puts it back when Zen closes. For a quieter page while you write:
				- ```lua
				  {
				    "folke/snacks.nvim",
				    opts = {
				      zen = { toggles = { lsg_codelens = false, lsg_strikethrough = false } },
				    },
				  }
				  ```
			- When your own config sets a `root_dir` for Marksman, it replaces the plugin's. Start it with the plugin's test for a Logseq graph, so Marksman stays out of Logseq graphs:
				- ```lua
				  vim.lsp.config("marksman", {
				    root_dir = function(bufnr, on_dir)
				      if require("lsg").garden_root(bufnr) then
				        return
				      end
				      on_dir(vim.fs.root(bufnr, { ".marksman.toml", ".git" }))
				    end,
				  })
				  ```
			- Outside LazyVim, nvim-lint has no `condition` setting, so leave `markdownlint-cli2` out of your `linters_by_ft.markdown` or check `require("lsg").garden_root()` before you call `require("lint").try_lint()`.
			- `cmd` sets the command that starts the server, `{ "lsg", "lsp" }` by default.
		- ### 5. Ask what the cursor is on
			- Put the cursor on a page link, tag, block reference or property and run:
				- ```vim
				  :lua vim.print(vim.lsp.get_clients({ name = "logseq_gardener" })[1]:request_sync("lsg/occurrence", vim.lsp.util.make_position_params(0, "utf-8"), 5000, 0).result)
				  ```
			- The answer names what is under the cursor and the page or block it leads to. An alias gives the page that declares it, a journal date in any format Logseq accepts gives the journal, and a link to a page with no file says so.
		- ### 6. Follow a link, list references and read a hover
			- Put the cursor on a page link, a tag, an alias, a journal date, a `((block reference))`, an `{{embed}}` or a page name in a property such as `tags::`, then use one of these:
				- | Action | Neovim | LazyVim |
				  | --- | --- | --- |
				  | Go to the page or block | `CTRL-]` or `:lua vim.lsp.buf.definition()` | `gd` |
				  | List the places that name it | `grr` | `gr` |
				  | Show it in a hover window | `K` | `K` |
				  | Highlight the other places in this page that name it | `:lua vim.lsp.buf.document_highlight()` | when the cursor rests |
				  | Jump to the next or previous of those places | | `]]` and `[[` |
			- `ar` and `ir` select the link under the cursor, `r` for **r**eference, Logseq's name for a link. `ar` is the whole link, `[[Fruit/Apple]]`, `#sweet`, `#[[multi word]]` or `((block ref))`, and `ir` is the page name or the block id inside it. In `[label]([[Page]])` the link is the `[[Page]]` inside the parentheses. A block's own `id::` value, a property key and the date of a `SCHEDULED:` line are links too, and `ir` takes the same text as `ar` on them. So `yar` copies the link, `var` selects it and `cir` changes the page it names. `\yl` copies the link as a reference to paste in another block: `[[Page]]` for a page or a tag, and `((id))` for a block reference or a block's own `id::` value. A planning date has no reference to paste, so there `\yl` says that no Logseq link is under the cursor. When the cursor is on plain text, `ar`, `ir` and `\yl` say that no Logseq link is under the cursor.
			- A click on a link, a tag, a page name in a property or a block reference opens it, as `gd` does and as a click does in Logseq, and `Ctrl-o` comes back. A click on plain text or past the end of a line only moves the cursor, a drag across a link selects text, and a click in a window with `'winfixbuf'` set opens nothing. lsg sets the click on the release of the left button, `<LeftRelease>`; set `keys = { link_click = false }` to keep a click for moving the cursor only.
			- `\s`, or `:Lsg split`, opens the page or block under the cursor in a split to the right, where Logseq's right sidebar sits, and puts the cursor there. `s` is for Logseq's right **s**idebar, and for the **s**plit that takes its place. A link to a page with no file opens a new buffer, as `gd` does, where Vim's `Ctrl-w ]` stops with `E429`. `Ctrl-o` in the split comes back to the link, and `Ctrl-w c` closes the split. A Shift-click on a link does the same, as in Logseq, when the terminal passes Shift-click to Neovim. Most terminals keep Shift-click for selecting text instead; in Ghostty, `mouse-shift-capture = true` in its config passes it on. Set `keys = { link_shift_click = false }` to keep Neovim's own Shift-click, which extends a selection.
			- `\l` shows a menu of what you can do with the link under the cursor: open it, open it in a split, list its references, show its hover and hierarchy, rename the page, copy its reference, and create the page when it has no file. Each entry shows its own key, so `\l` reminds you of a key you have forgotten.
			- Go to definition opens the page's file, and puts the cursor on the block for a block reference. A link to a page or journal that has no file opens a new buffer at the path Logseq would create, such as `pages/Fruit___Quince.md` or `journals/2026_01_04.md`. The file appears when you save the buffer. On the date of a `SCHEDULED:` or `DEADLINE:` line, such as `<2026-12-04 Fri>`, go to definition opens that day's journal. On a property key, such as `serves` in `serves:: 8`, go to definition opens the page named after the key, as a click on the key does in Logseq, and hover shows that page. A key written with `_`, such as `due_date`, leads to `due-date`, the page Logseq creates. A graph whose `logseq/config.edn` sets `:property-pages/enabled? false` draws its keys as plain text in Logseq, and the server gives its keys no page.
			- References from a link list every place that names the same page by its title or by one of its aliases. With the cursor in ordinary text, references list the places that link to the page you are in. On a block reference or an `id::` value they list the references and embeds of that block.
			- References on a journal, or on a link to one, also list each task whose `SCHEDULED:` or `DEADLINE:` date is that day, done or not. Logseq shows those tasks under "SCHEDULED AND DEADLINE" on today's journal; `gr` in any journal lists the ones for its day, and `gr` on the date of a `SCHEDULED:` or `DEADLINE:` line lists the same as `gr` in that day's journal.
			- References on a `{{query …}}` list the blocks the query matches, as Logseq shows them below the query: a block whose parent block also matches is left out, and so is the block that holds the query. A block matches a page it names in a property value too, such as `authors:: Ann Lee, Bo Chen` when your `logseq/config.edn` lists `authors` in `:property/separated-by-commas`. A query for pages, such as `{{query (page-property type [[Category]])}}`, lists the start of each page's file. References anywhere from `#+BEGIN_QUERY` to `#+END_QUERY` list what the map's `:query` matches when it is in the simple query language, such as `{:query [[Fruit/Pear]]}` or `{:query "(task TODO)"}`. `:remove-block-children? false` keeps a block whose parent block also matches. A Datalog `:query`, a vector with `:find`, over pages lists the start of each page's file it matches, after its `:result-transform`; a `:view` is left out, since the list takes its place. A Datalog `:query` over blocks, or with a form `lsg` does not run, shows a warning that names the form. A query that does not parse shows its error as a warning. The first query after the server starts reads the references of every page and takes about two seconds on a graph of ten thousand pages; later queries take about 70 ms, and a query after an edit takes about 400 ms.
			- On a `{{namespace Fruit}}`, `K` shows the tree of pages under `Fruit` that Logseq draws in place of the macro, each page by the last part of its name, and `gr` lists the file of each of those pages so you can open one. The macro can name the namespace as a link, `{{namespace [[Fruit]]}}`, in any letter case. A namespace parent that has no file, such as `Fruit/Apple` when only `Fruit/Apple/Red` has one, appears in the tree and has no place in the list. A page that has no file and that only a link, tag or property value names, such as `[[Fruit/Quince]]`, also appears in the tree, as Logseq lists it, and has no place in the list.
			- Highlights mark the places in the open page that references would list there: links, tags and alias names of the same page, references and embeds of the same block, lines that write the same property key, and, for a journal, the `SCHEDULED:` and `DEADLINE:` dates of its day. The page's own `alias::` names and the `id::` value of a referenced block are marked as writes. Plain text gets no highlight. LazyVim highlights them when the cursor rests and maps `]]` and `[[` to jump between them in buffers the server attaches to, in place of the Markdown maps that jump between headings.
			- Neovim also colours Logseq syntax that Tree-sitter's Markdown grammar does not know, from the server's semantic tokens: page links and the page names in `alias::`, `tags::` and the keys your `logseq/config.edn` lists in `:property/separated-by-commas` with the colour scheme's type colour (`@lsp.type.class`), tags with its attribute colour (`@lsp.type.decorator`), block references and block embeds with its macro colour (`@lsp.type.macro`), property keys with its property colour (`@lsp.type.property`), `SCHEDULED:` and `DEADLINE:` dates with its number colour (`@lsp.type.number`), task markers such as `TODO` and `DONE` with its keyword colour (`@lsp.type.keyword`) and priorities such as `[#A]` with its constant colour (`@lsp.type.enumMember`). The first line of a `DONE`, `CANCELED` or `CANCELLED` block is struck through (`@lsp.mod.deprecated`, linked to `DiagnosticDeprecated`), and its plain text has the comment colour (`@lsp.type.comment`), as Logseq draws a finished task struck through and faded. Highlighted text, `^^text^^` or `==text==`, has the yellow background Logseq draws, from the plugin's `LsgHighlight` group; `:hi link LsgHighlight Search` gives it your colour scheme's search colour instead. A macro's opening braces and name, such as `{{query` or `{{renderer`, and its closing braces have the function colour (`@lsp.type.function`), so a query or a video stands out from the block's text, as Logseq draws the macro as what it renders. The property lines Logseq hides, such as `id:: …` under a referenced block, `collapsed:: true` under a folded one and the keys your `logseq/config.edn` lists in `:block-hidden-properties`, have the comment colour (`@lsp.type.comment`) from the key to the end of the value, so they recede behind the block's text. The lines that open and close a block, such as `#+BEGIN_QUERY` and `#+END_QUERY`, `#+BEGIN_NOTE` and `#+END_NOTE` or `#+BEGIN_SRC` and `#+END_SRC`, have the keyword colour (`@lsp.type.keyword`) on `#+BEGIN_` or `#+END_` and the block's name, so you can see where a query, a callout or a code block starts and ends; Logseq draws the block in place of those lines. Each line of a drawer, such as a task's `:LOGBOOK:` with its `CLOCK:` lines and `:END:`, has the comment colour, as Logseq shows a drawer folded and faded. When you add a key to `:block-hidden-properties` or `:property/separated-by-commas` and save `logseq/config.edn`, the pages you have open take the new colours without an edit. To change one, link its group to another, such as `:hi link @lsp.type.decorator.markdown Special`. `:Inspect` shows the groups under the cursor.
			- Hover on a page link shows the page's title, its aliases, how many places name it and its first lines. Below them a Hierarchy list shows the pages under it, as Logseq does at the bottom of a page, including pages that only links name; with `:lsg/hierarchy-rows :with-files` in the graph's `logseq/config.edn`, the list holds only pages with a file. Press `K` on `[[My/AI]]` to see every page under `My/AI/`. Hover on a block reference shows the block's text below its page and parent blocks. Hover on the date of a `SCHEDULED:` or `DEADLINE:` line shows that day's journal, as hover on a link to it does.
			- `gx` on a `{{youtube-timestamp 99}}` opens the video in your browser from 1:39, as a click on the timestamp plays the video from there in Logseq. The video is the last `{{video https://www.youtube.com/…}}` or `{{youtube …}}` before the timestamp on the page, counting the videos that an `{{embed [[…]]}}` or `{{embed ((…))}}` before it shows, as Logseq does. So a page of notes can embed the page that holds the video and list its timestamps underneath. A timestamp with no YouTube video before it opens nothing. `gx` is Neovim's own key for opening the link under the cursor (think "go to the eXternal link"); it asks the server for document links, so it needs no setup.
			- `gx` on a link or image to a file in `assets/`, such as `[report](../assets/report.pdf)`, opens the file in the program your system uses for it, from any folder you started Neovim in, as a click on the link does in Logseq. A link to a file that does not exist gets a warning instead.
		- ### 7. Complete links, tags, block references, properties, asset files and dates
			- Completion works with Neovim's built-in completion and with a completion plugin such as `blink.cmp`. Type one of these and pick an item from the menu:
			- | You type | The menu offers |
			  | --- | --- |
			  | `[[` | Page titles, aliases, namespace pages and journal titles, pages that only links, tags and property values name, the page Logseq makes for each property key, such as `rating` for `rating::`, and the pages Logseq creates in every graph, such as `TODO`, `WAITING`, `A` and `Contents`, as Logseq offers them. Their items say `linked, no file yet`, `property, no file yet` and `built-in page`. After `[[Fruit/` the pages one level beneath `Fruit` come first. `[[2026-01-04` offers that day's journal title in your graph's format, and `[[today`, `[[tomorrow` and `[[yesterday` offer the journal of that day. |
			  | `#` | The same names. A name with a space is written as `#[[multi word]]`. |
			  | `((` | Blocks, matched by words from their first line. The item inserts the block's id. After three typed characters the menu also offers blocks without an `id::`. |
			  | The first letters of a key on a property line | Property keys used in the graph. |
			  | `key::` | Values already written for that key, as in Logseq. In `tags::`, `alias::` and the keys of `:property/separated-by-commas`, type `#` or `[[` for every page. |
			  | `](../assets/` in a link or an image | The files in your graph's `assets/` folder and its subfolders. The item inserts the file's name and the closing `)`. |
			  | `SCHEDULED: <` or `DEADLINE: <` on a line of its own under a block | Today, tomorrow and the twelve days after them, written as Logseq writes them, such as `2026-12-04 Fri`. The item inserts the date and the closing `>`. |
			  | `<` where the text of a line starts, such as `- <` | Logseq's block commands: `Quote`, `Src`, `Query`, `Note`, `Tip`, `Warning` and the rest, matched by the letters after the `<`. The item writes the empty block, such as `#+BEGIN_QUERY` … `#+END_QUERY`, or a code fence for `Src`. |
			  | `/` where the text of a line starts or after white space, such as `- see /` | Logseq's `/` commands that write text: `Page reference`, `Page embed`, `Block reference`, `Block embed`, `Underline`, `Today`, `Tomorrow`, `Yesterday`, `Current time`, `Query`, `Query function`, `Embed HTML`, `Embed Video URL` and `Embed Twitter tweet`, matched by the letters after the `/`. |
			- An alias shows the page it belongs to and inserts the alias as its page writes it.
			- When a pairing plugin such as `mini.pairs` has already written `]]` or `))` after the cursor, the chosen item replaces that pair, so the line ends with one pair.
			- Picking a block without an `id::` gives it one, as Logseq does when you copy a block reference: the item inserts a new id, and the server writes `id:: <new id>` under the block's first line, after any properties it already has. On a block that opens with a code block, a quote or a table, the id goes on the bullet's line and the text moves down a line, as Logseq writes it. When the block is in another file, Neovim changes that file's buffer and leaves it unsaved; run `:wall` to write it. If the block changed after the menu opened, the server writes nothing and says why, and the reference names an id that no block has yet.
			- The block you are typing in is left out of the `((` menu.
			- To link a file from `assets/`, type `![photo](../assets/` and a few letters of its name. A space in the name is written as `%20`, which Logseq reads as a space. The menu leaves out hidden files and the `.dvc` files that DVC writes.
			- To schedule a task, write `SCHEDULED: <` on the line under it, indented like its text, and pick a day. `tom` keeps tomorrow, `fr` the Fridays, and a typed date such as `2026-12-25` gets its weekday. Picking a day in `<2026-12-04 Fri 10:00 .+1d>` changes the date and weekday and keeps the time and the repeater. `DEADLINE: <` works the same way.
			- To write a query block, type `- <que` and pick `Query`. The server writes `#+BEGIN_QUERY`, an empty line and `#+END_QUERY`, each line at the indent of the block's text, and with `blink.cmp` or another plugin that takes snippets the cursor lands on the empty line, where Logseq puts it. `<src` writes a code fence with the cursor after the opening backticks, where the language goes. A `<` in the middle of a line opens no menu.
			- To link today's journal, type `/tod` and pick `Today`: the server writes `[[` and the journal's title in the graph's format and `]]`, by the local date, as Logseq's `/Today` does. `/Underline` writes `<ins></ins>` and `/query` writes `{{query }}`, with the cursor inside when the editor takes snippets. A `/` inside a word or a path, as in `and/or`, opens no menu. To make a block a task, type `/todo` anywhere in it and pick `TODO`: the server removes what you typed and writes `TODO` at the start of the block, as Logseq does. `/DONE`, `/LATER` and the other markers work the same way. `/doing` and `/now` also start the clock in the block's `:LOGBOOK:` drawer, and `/done` on a running task stops it, as Logseq does and as `\t` does below. `/a`, `/b` and `/c` write the priority after the marker, and `/h1` to `/h6` make the block a heading. To schedule a block, type `/sched` anywhere in it and pick `Scheduled`: the server writes `SCHEDULED: <2026-12-05 Sat>` with today's date on the line after the block's first line, where Logseq's date picker starts. To pick another day, put the cursor after the `<` and choose from the dates the server offers there. `/dead` writes a `DEADLINE:` line the same way, and a block that has the line already gets today's date in it. To number a block, type `/num` in it and pick `Number list`: the server writes `logseq.order-list-type:: number` under the block's first line and its other properties, and Logseq shows the block as the next item of a numbered list. Pick `Number list` again in a numbered block to remove the line. To number a list of steps, type `/num` in the block above them and pick `Number children`: each block one level under it gets the line. When one of them is numbered already, the command removes the line from all of them instead, as Logseq does. To start a code block, type `/code` and pick `Code block`: the server writes an opening and a closing fence on lines of their own, at the block's indent, with the cursor after the opening backticks, where you type the language. `/calc` writes a `calc` block in the same way, with the cursor on its empty line. To use a template, type `/` and part of the template's name, such as `/weekly`, and pick `Template: Weekly`: the server copies the block that writes `template:: Weekly` and its children, as Logseq's `/Template` does. In an empty block the template takes the block's place; under a block with text it goes after the block, or first among the block's children when it has some. The copy leaves out the `template::`, `template-including-parent::` and `id::` lines and the template block itself when that block writes `template-including-parent:: false`, and writes today's journal for `<% today %>`, the time for `<% time %>` and a link to the page for `<% current page %>`. A date in words, such as `<% next friday %>`, stays as written. Logseq's `/Date picker` is not offered.
			- `[[today` works as Logseq's `/today` command does: the menu's first item is today's journal title, marked `today`, and choosing it writes the title, such as `[[Dec 2nd, 2026]]`. The first three letters are enough, so `[[tom` offers tomorrow's journal and `[[yes` yesterday's. The day is the date on your computer's clock.
		- ### 8. Rename a page or a tag
			- Put the cursor on a page link, a tag or a page name in a property such as `tags::`, or anywhere in the ordinary text of the page you want to rename. Then press `grn`, or `<leader>cr` in LazyVim, or run `:lua vim.lsp.buf.rename()`. Neovim shows the page's current title; type the new one and press Enter.
			- The rename rewrites every `[[link]]`, `#tag`, `{{embed}}` and property value that names the page, renames its namespace children, so `Fruit/Apple` follows `Fruit`, and renames each page file as Logseq would name it. A link written with one of the page's aliases stays as written, because it still leads to the page. The cursor on an alias renames the page the alias belongs to.
			- Neovim writes the renamed files at once and leaves the other changed files as unsaved buffers. Run `:wall` to write them.
			- A tag is a page, so renaming `#todo` works the same way, also when the page has no file. When the new name has a space, `#todo` becomes `#[[new name]]`.
			- To merge two pages, rename one to the title of the other, in any letter case, as in Logseq. Every link to the renamed page then names the other page, the renamed page's blocks arrive at the end of the other page, and the renamed page's file is deleted. Neovim deletes the file at once and closes its buffer. When you start the rename in the page you are renaming, Neovim then shows the other page, as Logseq does. Run `:wall` to write the other page and the links.
				- The renamed page's properties, other than `title::`, arrive as the properties of one block ahead of its blocks. An `alias::` line names no page from a block, so write the aliases you want to keep at the top of the other page.
				- Namespace children keep their names: after merging `Fruit` into `Crop`, `Fruit/Apple` is still `Fruit/Apple`. Rename each child you want under the other page.
				- A deleted file does not come back with `u`. Commit the graph to git before a merge so that `git restore` can undo it.
			- The server refuses a name that is an alias of another page and shows the reason. A journal takes no part in a merge.
			- A journal keeps its file name. Renaming a journal writes the new title to a `title::` property at the top of its file.
		- ### 9. Rename a property key
			- Put the cursor on the key of a property line, such as `type` in `type:: book`, and press `grn`, or `<leader>cr` in LazyVim, or run `:lua vim.lsp.buf.rename()`. Neovim shows the key as that line writes it; type the new key and press Enter.
			- The rename replaces the key on every `key::` line of the graph, in the properties at the top of a page and in the properties of a block, and leaves the values as they are. Neovim leaves the changed files as unsaved buffers. Run `:wall` to write them.
			- Keys match as Logseq reads them: `Type::` and `TYPE::` are the key `type`, and `due_date::` is the key `due-date`. The new key is written as you type it.
			- When other blocks already write the new key, the rename goes ahead and the two keys become one. When one block writes both keys, the server refuses and names the file and line, because Logseq reads one value for a key on a block. Remove one of the two lines and rename again.
			- The server refuses to rename a key that Logseq uses itself, such as `id`, `title`, `alias`, `tags` or `collapsed`, and refuses such a key as the new name. It also refuses a new key with a space, a colon, a quote or a bracket, which Logseq would not read as a key.
			- A query such as `{{query (property type book)}}`, a `query-properties::` value and a setting in `logseq/config.edn` that names the key keep the old name. Change those by hand. The page named like the key, and the links to it, stay as they are. To rename that page too, rename it from a link to it.
		- ### 10. Read the diagnostics
			- The server marks these problems in a page:
				- a `((uuid))` or `{{embed ((uuid))}}` whose id no block in the graph has, as an error;
				- an `id::` value that more than one block writes, as an error on each of those blocks. Logseq keeps the id on one block and gives the others a new id, so references to them stop working;
				- a `{{embed [[page]]}}` whose page has no file, as a warning;
				- a link or an image to a file in `assets/` that does not exist, such as `![photo](../assets/photo.png)`, as a warning;
				- a `SCHEDULED:` or `DEADLINE:` date whose weekday names another day, such as `Mon` in `<2026-12-04 Mon>`, as a warning. Logseq reads the date and ignores the weekday, so its agenda shows Friday. To fix it, put the cursor on the weekday, press `gra`, or `<leader>ca` in LazyVim, and choose `Write the weekday Fri`.
				- a page name with a space or another character its published URL would percent-encode, as a warning, once you turn the check on as Keep page names URL-safe below describes.
			- `:lua vim.diagnostic.setqflist()` lists the problems the server has reported, and `]d` and `[d` move between the ones in the current buffer. If your configuration turns diagnostics off, `:lua vim.diagnostic.enable(true)` shows them.
			- The marks follow your edits, saved or not. Giving a block the missing id in another buffer clears the error on the reference, and changing one of two equal ids clears both errors. The warning on a link to an asset goes away when the file appears in `assets/`.
			- A link or tag to a page without a file gets no mark, because linking a page is how Logseq creates it.
			- #### Keep page names URL-safe
				- If you want each page's name, file name and published URL to be the same string, add this line inside the map in your graph's `logseq/config.edn`:
				- ```clojure
				  :lsg/url-safe-page-names true
				  ```
				- The server then puts a warning on a page whose name has a space or another character its published URL would percent-encode, such as `#`, `?`, `:` or `,`. A letter outside ASCII, such as `é`, is allowed. The warning sits on the page's `title::` value, or on its first line when it has none, and shows only in pages you have open. Without the line, the server gives no such warning.
				- To fix the name, put the cursor anywhere on that line, press `<leader>ca` in LazyVim, or `gra`, and choose the suggested name. `Pear tart` becomes `Pear-tart`, `Q/Can I record here?` becomes `Q/Can-I-record-here`, `Link a Page, Follow It` becomes `Link-a-Page-Follow-It`, and `Music/Note/4/G#` becomes `Music/Note/4/G-sharp`. The fix is the same rename as `<leader>cr`: the file gets its new name and every link, tag, embed and property value follows.
				- When the suggested name is already another page's title, the action reads `Merge page into Pear-tart` and merges the two pages, as a rename to that title does. When it is another page's alias, Neovim marks the action `(disabled)` and shows why when you choose it.
				- A name whose fix is not obvious, such as `Plan *draft*`, keeps its warning and gets no action. Rename it yourself with `<leader>cr`.
				- The same line makes `lsg publish` report each page name that is not URL-safe, so a site build that fails on diagnostics catches a name you never opened. See Keep page names URL-safe in [[lsg/Ref/Publish-Options]].
		- ### 11. Fold the outline, list blocks and find pages
			- The server gives Neovim one fold per block that spans more than one line, from the bullet to the block's last child, and one fold per drawer, such as a task's `:LOGBOOK:` … `:END:`. The plugin folds with them in a graph. When a page opens, it closes every drawer and each block that has a `collapsed:: true` line, as Logseq shows them. It closes them again when Neovim reads the page again, as after an agent or another program saves it, and in a window that shows the page for the first time. Coming back to a page in the same window keeps the folds you opened and closed.
			- `zc` closes the block under the cursor, `zo` opens it, `za` toggles it and `zM` and `zR` close and open every block. `zC` and `zA` follow Neovim: on an open block they close every block around the cursor, up to the top-level one. A closed fold shows the block's first line, or a drawer's `:LOGBOOK:` line.
			- `gO`, or `<leader>ss` in LazyVim, lists the page's blocks as a tree. A heading block shows without its `#` marks.
			- `:lua vim.lsp.buf.workspace_symbol()`, or `<leader>sS` in LazyVim, finds pages and journals by part of their title or of an alias. An alias match shows the alias next to the page, and choosing a page opens its file.
			- A fold key also writes the fold to the page, as Logseq does. When `zc`, `zo`, `za`, `zC`, `zO`, `zA`, `zM` or `zR` closes a block that has children, the plugin adds `collapsed:: true` after the block's first line and its properties; when the key opens it, the plugin removes that line. Save the page and Logseq shows the same blocks collapsed, and Neovim closes them the next time it opens the page. `u` undoes the line. A block without children gets no line. A mouse click that folds a block writes the line too: a click in the fold column, or in LazyVim a click on the line number beside the block.
		- ### 12. Open a day's journal
			- `\jj` opens today's journal, and `\jt` and `\jy` tomorrow's and yesterday's. `:Lsg journal 2026-01-04` opens the journal of a date in any format Logseq accepts, and `:Lsg journal` alone opens today's.
			- `]j` opens the journal of the day after the one you are reading, and `[j` the day before, as `g n` and `g p` do in Logseq. The `j` stands for journal, and `]` and `[` are the keys LazyVim uses for next and previous, as in `]d` for the next diagnostic. From a page that is not a journal, `]j` opens tomorrow and `[j` yesterday. A day with no journal still opens, so you can step through a week one day at a time. `:Lsg journal next` and `:Lsg journal previous` do the same.
			- A journal that has no file opens as a new buffer at the path Logseq would create, such as `journals/2026_01_04.md`. The new journal starts with one empty block, `-`, unless a journal template fills it. Press `A` and type, and the text follows the dash after a space. The file appears when you save the buffer.
			- When your `logseq/config.edn` names a journal template, as `:default-templates {:journals "Daily"}` does, `:Lsg journal` opens a new journal of today or a later day, such as `:Lsg journal tomorrow`, with that template's blocks already written, as Logseq fills an empty journal of today or later when it shows it. The blocks are the ones `/Template` writes, with a link to the journal for `<% current page %>`. An earlier day's journal gets none, and a journal gets them only while it has no blocks; the buffer stays unsaved until you write it.
			- The command needs the server, so open a page of the graph before you run it.
		- ### 13. Open or create a page by its name
			- Press `\p`, for "page", type a name such as `Fruit/Plum` and press Enter. The key types `:Lsg page ` for you, and the command line completes the name from the graph's pages, aliases and namespaces, as `[[` does: after `Fruit/` the pages one level beneath `Fruit` come first. LazyVim's `blink.cmp` shows the names as you type; in plain Neovim press `Tab`. `:Lsg page` with no name does what `\p` does: the command puts `:Lsg page ` back on the command line for you to type the name.
			- A name that is a page's title or one of its aliases opens that page, in any letter case, so `:Lsg page Malus` opens `pages/Fruit___Apple.md` when `Fruit/Apple` has the alias `Malus`. A date opens its journal.
			- Any other name opens a new buffer at the file Logseq would create under your graph's `:file/name-format`, such as `pages/Fruit___Plum.md`. The new page starts with one empty block, `-`. A link followed with `gd` to a page with no file opens the same way. The first character you type after the lone dash follows a space. The file appears when you save the buffer, so a page you change your mind about leaves nothing behind. For a name beneath a page that has no file, such as `Fruit/Quince/Seed`, the command opens a buffer at `pages/Fruit___Quince___Seed.md` and, as Logseq does, makes no file for `Fruit/Quince`.
			- In a graph whose `logseq/config.edn` sets `:lsg/url-safe-page-names true`, a new name that is not URL-safe, such as `Pear tart`, asks first: the menu offers the suggested name, `Pear-tart`, and the name you typed. Pick one to open it.
			- Press `\P` to start the name in the current page's namespace. On `LazyVim/Log/26/12/05-Sat` it types `:Lsg page LazyVim/Log/26/12/`, ready for `06-Sun`.
			- The command needs the server, so open a page of the graph before you run it. It works the same for a graph in a folder of a repository, such as `docs/graph/`, because the server's root is the folder that holds `logseq/config.edn`.
		- ### 14. Read a block reference in place
			- Logseq shows a block reference as the text of the block. The server gives Neovim an inlay hint after each `((uuid))` and each `{{embed ((uuid))}}`: the first line of the referenced block, which Neovim draws as virtual text after the reference. The plugin turns the hints on in a graph.
			- After `((66f1a2b0-0000-4000-8000-000000000001))`, Neovim then shows `An apple is red or green.`, the first line of the block with that id. The file stays as written.
			- A hint shows a heading without its `#` marks and stops after 60 characters with `…`. A reference to an id that no block writes gets a diagnostic and no hint.
			- A hint follows the referenced block. When the block changes in another buffer, or in its file through Logseq or git, the server asks Neovim to fetch the hints again, and the hint in a visible window shows the new text.
			- Logseq shows how long a task ran beside a `TODO`, `LATER` or `DONE` block whose logbook holds finished `CLOCK:` lines. The server gives Neovim the same total as an inlay hint at the end of the block's first line, such as `1h20m`. A running task, a graph that sets `:feature/enable-timetracking? false`, and a logbook whose lines add up to no time get no hint.
			- `<leader>uh` in LazyVim, or `:lua vim.lsp.inlay_hint.enable(not vim.lsp.inlay_hint.is_enabled())`, turns the hints off and on.
		- ### 15. Copy a reference to a block
			- Logseq's "Copy block ref" gives a block an id and copies `((id))`. Put the cursor anywhere in a block and press `\yr`, for "yank reference", or run `:Lsg ref`. The reference, such as `((66f1a2b0-0000-4000-8000-000000000001))`, goes to the unnamed register and to the system clipboard, so `p` pastes it. `\ye`, or `:Lsg embed`, copies `{{embed ((id))}}`.
			- A block without an `id::` gets one where Logseq writes it: under the block's first line, after any properties it already has. Neovim changes the buffer and leaves it unsaved, so write it with `:w`.
			- The server copies nothing and says why when the cursor is in the page properties above the first block, or when another block writes the same id and Logseq keeps the id on that block.
		- ### 16. Create the file of a linked page
			- Put the cursor on a link, a tag, an embed or a page name in a property such as `tags::` whose page has no file, and press `gra`, or `<leader>ca` in LazyVim, or run `:lua vim.lsp.buf.code_action()`. The menu offers `Create the page Fruit/Quince`, or `Create the journal Jan 4th, 2026` for a date.
			- Choosing it opens a buffer for the file Logseq would create, such as `pages/Fruit___Quince.md` or `journals/2026_01_04.md`, with one empty bullet, `-`, as Logseq saves an empty block. A journal of today or a later day gets the blocks of your journal template instead, when `logseq/config.edn` names one, as `:Lsg journal` writes them. Your cursor stays where it was. Neovim leaves the new buffer unsaved, so run `:wall` to write the file.
			- With a visual selection, the menu offers one action for each page without a file that the selection names.
			- The menu offers nothing for a page that has a file, and nothing when a file with text is already at the path Logseq would create.
		- ### 17. Turn a block into a page
			- When the blocks nested under a block have grown into a page of their own, put the cursor on that block's first line or on one of its properties and open the same menu with `gra`, or `<leader>ca` in LazyVim. For the block `- Pear tart` the menu offers `Turn into the page Pear tart`.
			- Choosing it opens a buffer for `pages/Pear tart.md` that holds the nested blocks, with the first of them at the top level. In the page you are on, the nested blocks are gone and the block reads `- [[Pear tart]]`. A heading, a task marker such as `TODO` and a priority stay in front of the link, the block keeps its properties, and its `collapsed::` line goes because it has nothing left to collapse.
			- A block that already reads `- [[Pear tart]]` keeps its line, and its nested blocks go to the page the link names.
			- Neovim leaves both buffers unsaved, so run `:wall` to write them. `u` in the page you are on brings the nested blocks back.
			- When the page already has a file, the menu offers `Add to the page Pear tart` in place of `Turn into the page Pear tart`. Choosing it adds the nested blocks to the end of `pages/Pear tart.md`, after its last block, and changes the page you are on in the same way. A first line that spells an alias of a page adds to that page, and one that spells the date of a journal with a file adds to that journal, under the title `Add to the journal Jan 4th, 2026`.
			- The menu offers either action only for a block that has nested blocks and whose first line is plain text or one page link. It offers nothing when the first line holds a tag, a second link or other markup, when the name is an alias of two pages, and when the block names the page it is on.
		- ### 18. Move a block to its next task state
			- Logseq's "Toggle TODO" shortcut, `mod+enter`, moves a block from no marker to `TODO`, then `DOING`, then `DONE`, then back to no marker. Put the cursor anywhere in a block's own lines and press `\t`, for "task", or run `:Lsg task`. `- Pear tart` becomes `- TODO Pear tart`, and each further press writes `DOING`, then `DONE`, then takes the marker away. In a heading block the marker goes after the `#` marks, as in `- ## TODO Plans`. Neovim leaves the buffer unsaved, and `u` takes the change back.
			- If you forget the key, search for `todo` or `task` in LazyVim's keymap list, `<leader>sk`. In insert mode, type `/todo`, or `/t` and press Enter, to put `TODO` at the start of the block, as `/TODO` does in Logseq.
			- To move several blocks at once, select their lines with `V` and press `\t`, or run `:'<,'>Lsg task`. Each block that has a line in the selection moves from its own marker, so `TODO` becomes `DOING` while `DOING` becomes `DONE`, as Logseq does for selected blocks. A block nested under a selected block changes only when one of its own lines is selected. One `u` takes the whole change back.
			- A block without a marker gets `LATER`, and `LATER` moves on to `NOW` and `DONE`, unless `logseq/config.edn` sets `:preferred-workflow :todo`. Logseq makes the same choice. A marker outside the two cycles, such as `WAITING` or `CANCELED`, is replaced by the first marker of the cycle.
			- A graph tracks time unless `logseq/config.edn` sets `:feature/enable-timetracking? false`. There the server writes the logbook as Logseq does. The step from `TODO` to `DOING`, or `LATER` to `NOW`, adds an open clock line to the block's `:LOGBOOK:` drawer, and creates the drawer after the block's properties when the block has none:
				- ```
				  - DOING Sow the beans
				    :LOGBOOK:
				    CLOCK: [2026-12-03 Thu 15:20:11]
				    :END:
				  ```
			- The step to `DONE` closes that line with the time it ended and how long it ran, `CLOCK: [2026-12-03 Thu 15:20:11]--[2026-12-03 Thu 15:45:00] =>  00:24:49`. The time comes from your computer's clock. When `:logbook/settings` sets `:with-second-support? false`, the times leave out the seconds.
			- The server changes nothing and says why when the cursor is in the page properties above the first block, and when the block's first line is empty, a property, or the start of a code block, a quote or a table.
			- In a range, the server leaves those blocks as they are and changes the others.
		- ### 19. Set a block's priority
			- Logseq's `/A`, `/B` and `/C` commands write the priority `[#A]`, `[#B]` or `[#C]` into a block. Put the cursor anywhere in a block's own lines and press `\a`, `\b` or `\c`, the priority's letter, or run `:Lsg priority A`. `- TODO Pear tart` becomes `- TODO [#A] Pear tart`: the priority goes after the task marker, and after the `#` marks of a heading block. `\c` then writes `[#C]` in place of `[#A]`. Neovim leaves the buffer unsaved, and `u` takes the change back.
			- To set the priority of several blocks at once, select their lines with `V` and press `\b`, or run `:'<,'>Lsg priority B`. Each block that has a line in the selection gets the priority, and one `u` takes the whole change back.
			- The server changes nothing and says why when the block has the priority already, when the cursor is in the page properties above the first block, and when the block's first line is empty, a property, or the start of a code block, a quote or a table. In a range, it leaves those blocks as they are and changes the others.
			- To take a priority away, delete it, for example with `daW` on `[#A]`.
		- ### 20. List a page's unlinked references
			- Below each page, Logseq lists its unlinked references: blocks on other pages that write the page's title or one of its aliases as plain text, without `[[ ]]` or `#`. Open a page, such as `Fruit/Pear`, and press `\u`, for "unlinked", or run `:Lsg unlinked`. The quickfix list opens with one line for each block that writes `fruit/pear` in any letter case, with the cursor on the name. Press `Enter` on a line to go there, and `]q` and `[q` to step through the list. To turn a mention into a link, put `[[` and `]]` around it.
			- A name counts only as a whole word: `fruit/pears` does not mention `fruit/pear`. A name inside a `:LOGBOOK:` drawer and the page's own blocks do not count, as in Logseq.
		- ### 21. List the pages under a namespace
			- On a namespace page, such as `Fruit`, Logseq shows a Hierarchy list of the pages under it, such as `Fruit/Apple` and `Fruit/Pear`. The server puts the count on the page's first line as a code lens, such as `2 pages under Fruit`. The pages are the rows of the Hierarchy that a hover on `[[Fruit]]` shows, and `:lsg/hierarchy-rows` in `logseq/config.edn` changes them the same way.
			- Open `pages/Fruit.md` and press `\h`, for "hierarchy", or run `:Lsg hierarchy`. The list holds each page under `Fruit` at any depth, such as `Fruit/Apple`, `Fruit/Apple/Red Delicious` and `Fruit/Pear`. Pick one to open its file. A page that has no file yet shows `(no file)`, and picking it opens a new buffer at the path the server would give it; save the buffer to create the page.
			- With the cursor on the first line, `<leader>cc` in LazyVim runs the code lens, which opens the same list.
			- A page with no pages under it, and a journal, gets no lens, and `\h` says there are none.
		- ### 22. Paste an image from the clipboard
			- In Logseq, pasting a screenshot into a block saves it in the graph's `assets/` folder and links it. Take a screenshot to the clipboard, put the cursor where the image belongs, and press `\i`, for "image", or run `:Lsg image`. The plugin saves the image as `assets/image_1766246400000_0.png`, where the number is the time of the paste in milliseconds, and puts `![image.png](../assets/image_1766246400000_0.png)` after the cursor, as `p` puts text. These are the file name and the link Logseq writes, so Logseq shows the image and a later paste in Logseq looks the same. The plugin creates `assets/` when the graph has none, and `u` takes the link back but leaves the file.
			- The plugin reads the clipboard with the tool img-clip.nvim uses: `wl-paste` on Wayland, `xclip` on X11, `pngpaste` on macOS and PowerShell on Windows. When none is installed, or the clipboard holds text, it says so and changes nothing. To fix the warning, install the tool for your system with your package manager: `wl-clipboard` on Wayland, `xclip` on X11 or `pngpaste` on macOS.
	- ## What the server reads
		- The server reads `:file/name-format`, `:journal/page-title-format`, `:journal/file-name-format`, `:preferred-workflow`, `:feature/enable-timetracking?`, `:logbook/settings`, `:default-templates` and `:hidden` from `logseq/config.edn`, then every Markdown file beneath `pages/` and `journals/`. It skips names that start with a dot, `node_modules` and the paths `:hidden` lists. On the encode garden, about 9,300 pages and 525 journals, reading takes a little over a second, and Neovim shows the progress. [[lsg/Ref/Language-Server/Performance]] records how long the server takes to load that graph and to answer each request.
		- The text in an open buffer takes the place of its file until you close the buffer, so the server sees edits you have not saved.
		- When the Logseq app, git or another program changes a file, the server reads it again. A change to `logseq/config.edn` reads the whole graph again.
		- The server writes no file and offers no formatting: Neovim applies each edit the server sends. A rename changes only the names it replaces, so the tab indentation of your outline stays as you wrote it.
	- ## Troubleshooting
		- If no client attaches, run `:checkhealth lsg`. It checks that a folder at or above the file holds `logseq/config.edn` and that Neovim can run `lsg`. The buffer's filetype must be `markdown`.
		- If Neovim reports that `lsg` is not executable, run `command -v lsg` in the shell you start Neovim from. [[lsg/How-To/Install-with-mise]] shows how to put `lsg` on your `PATH`.
		- If Marksman or another Markdown server reports every link to a page without a file as an error, run `:checkhealth lsg`. The plugin keeps Marksman out of Logseq graphs unless your config sets its own Marksman `root_dir`; step 4 shows how to start that function with `require("lsg").garden_root`. In Logseq, linking a page is how you create it, so the error is wrong for a Logseq graph.
		- `:lua vim.cmd.edit(vim.lsp.log.get_filename())` opens the log that holds the server's messages.
		- If a table's top and bottom borders sit left of its rows, the table is in a nested block and render-markdown.nvim is measuring the tabs before it as one column each. [[lsg/Rendering-in-Neovim]] explains why the fix belongs to the renderer. Until render-markdown.nvim releases a fix, load a fork that carries it:
		  ```lua
		  -- ~/.config/nvim/lua/plugins/render-markdown.lua
		  return {
		    {
		      "MeanderingProgrammer/render-markdown.nvim",
		      url = "https://github.com/codekiln/render-markdown.nvim",
		      branch = "fix/table-border-tab-indent",
		    },
		  }
		  ```
		- Run `:Lazy sync` after adding the file. Delete the file once render-markdown.nvim aligns the borders of tab-indented tables.
