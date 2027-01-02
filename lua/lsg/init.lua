-- lsg's Neovim plugin: starts `lsg lsp` in Logseq graphs and adds the `:Lsg` command and
-- its keys. `require("lsg").setup(opts)` turns it on; lazy.nvim calls it for `opts = {}`.
local M = {}

---@class lsg.Config
M.defaults = {
  -- The command that starts the language server. Unset, the plugin runs the `lsg` of its own
  -- release, which it downloads, or the `lsg` built in its folder; see lua/lsg/release.lua.
  ---@type string[]?
  cmd = nil,
  -- Keys set in a Logseq graph buffer, by action. `false` leaves a key unset.
  keys = {
    journal_today = "<localleader>jj",
    journal_tomorrow = "<localleader>jt",
    journal_yesterday = "<localleader>jy",
    -- s for scheduled: the tasks scheduled or due in the coming days, as Logseq lists them on
    -- today's journal.
    scheduled = "<localleader>js",
    -- n for NOW and NEXT: the results of the default queries Logseq shows below today's journal,
    -- which are NOW and NEXT in a new graph.
    now_next = "<localleader>jn",
    -- a for all: Logseq's Journals view, which Logseq calls all journals, with today's journal and
    -- the ones before it one after another.
    journals = "<localleader>ja",
    -- ~ for home, as `~` is the home folder in a shell: Logseq's `g h`, which opens the page
    -- `:default-home` names in `logseq/config.edn`, or the Journals view when it names none.
    home = "<localleader>~",
    journal_next = "]j",
    journal_previous = "[j",
    page = "<localleader>p",
    page_beside = "<localleader>P",
    -- R for recent: the last 15 pages opened, by title, newest first, as Logseq's Recent list in
    -- the left sidebar shows them. Lowercase r starts the replace keys.
    recent = "<localleader>R",
    hierarchy = "<localleader>h",
    -- g for graph, as Logseq's `g g` opens the graph view: the pages linked to and from this
    -- page, as the right sidebar's Page graph draws them. G, the larger graph, adds journals.
    graph = "<localleader>g",
    graph_journals = "<localleader>G",
    -- F for favorites, with Shift as in Logseq's `mod+shift+f`: the pages in `:favorites` in
    -- `logseq/config.edn`, with a first row that adds or removes this page. `favorite_toggle`
    -- adds or removes the page with no picker, and has no key by default.
    favorites = "<localleader>F",
    favorite_toggle = false,
    -- D for delete, with Shift for the bigger step, as lower-case `d` marks a task done: Logseq's
    -- Delete page, which asks first, moves the file to `logseq/.recycle/` and keeps the links.
    delete_page = "<localleader>D",
    search = "<localleader>/",
    -- k, as Logseq's own `mod+k` opens its search: the text of every block in the graph.
    blocks = "<localleader>k",
    unlinked = "<localleader>u",
    -- L for linked, the capital of `l` for link: Logseq's linked references, the blocks that link
    -- this page, in a split below it where you edit them. LazyVim's `gr` still lists each place.
    linked = "<localleader>L",
    ref = "<localleader>yr",
    embed = "<localleader>ye",
    -- p for page: copies the page's full name.
    name = "<localleader>yp",
    -- f for file: copies the full path of the page's file.
    path = "<localleader>yf",
    -- o for open: the page's file in the app the system uses for it, as Logseq's `mod+d mod+a`.
    -- O, the bigger open: the folder around the file, as Logseq's `mod+d mod+i`.
    open_file = "<localleader>o",
    open_folder = "<localleader>O",
    -- r: replace the block reference under the cursor, with the block's text or an embed.
    replace_text = "<localleader>rt",
    replace_embed = "<localleader>re",
    task = "<localleader>t",
    -- d for done: a click on Logseq's checkbox, which marks an open task DONE and opens a DONE one.
    done = "<localleader>d",
    -- T, the task key with Shift: a click on Logseq's marker switch, which puts a started task back
    -- to TODO or LATER and starts it again.
    switch = "<localleader>T",
    priority_a = "<localleader>a",
    priority_b = "<localleader>b",
    priority_c = "<localleader>c",
    -- H for heading; `h` opens the pages under this page. `2\H` sets heading 2.
    heading = "<localleader>H",
    -- n for number: Logseq's `t n`, which numbers the blocks or takes their numbers away.
    number_list = "<localleader>n",
    link_inside = "ir",
    link_around = "ar",
    -- O for outline: a Logseq block, beside LazyVim's `io` and `ao` for a code block. `iO` takes
    -- the block alone and `aO` the block with its children.
    block_inside = "iO",
    block_around = "aO",
    link_next = "]r",
    link_previous = "[r",
    copy_link = "<localleader>yl",
    link_menu = "<localleader>l",
    -- l for link, as Logseq's `mod+l`: in visual mode, makes the selection a Markdown link.
    link_selection = "<localleader>l",
    -- f for format, in visual mode, then the letter of Logseq's key: `mod+b` bold, `mod+i` italics,
    -- `mod+shift+h` highlight, `mod+shift+s` strikethrough. In normal mode `\f` opens the flashcards.
    bold = "<localleader>fb",
    italic = "<localleader>fi",
    highlight = "<localleader>fh",
    strike = "<localleader>fs",
    -- Vim's put in visual mode: a URL put over selected text, or text over a selected URL, makes
    -- a Markdown link, as Logseq's paste does. Every other put runs as before.
    paste = "p",
    paste_before = "P",
    -- A click on a link opens it, as Logseq does. Set on the button's release, so a drag that
    -- starts on a link still selects text.
    link_click = "<LeftRelease>",
    -- s: Logseq's right sidebar, and the split that takes its place. Opens the link under the
    -- cursor beside the page. Shift-click does the same, as it does in Logseq.
    link_split = "<localleader>s",
    link_shift_click = "<S-LeftMouse>",
    -- Switches beside LazyVim's own under `<leader>u`. X crosses out: the line through finished
    -- tasks. H: Logseq's highlights. The page counts on namespace pages have no key by default.
    toggle_strikethrough = "<leader>uX",
    toggle_highlight = "<leader>uH",
    toggle_codelens = false,
    -- P for page: format the Logseq page on save, which today aligns its tables.
    toggle_format = "<leader>uP",
    -- B for breadcrumb: the page's full name on the window's top line.
    toggle_winbar = "<leader>uB",
    -- M for macro: Logseq writes a block embed as the macro `{{embed ((id))}}`.
    toggle_embeds = "<leader>uM",
    -- Q for query: the results under each `{{query}}` and `#+BEGIN_QUERY`.
    toggle_queries = "<leader>uQ",
    -- Enter on a query's line picks one of its results and opens its page there, as a click on a
    -- result does in Logseq. Elsewhere Enter moves down a line, as in Vim.
    query_results = "<CR>",
    -- q for query, on the block of a `{{query}}` or `#+BEGIN_QUERY`: t switches its results between
    -- a table and a list, s sorts the table by a column, p chooses the columns, which Logseq
    -- keeps in `query-properties::`. e edits the query's results in a buffer of their own, where
    -- `:w` saves each block to its page.
    query_edit = "<localleader>qe",
    query_table = "<localleader>qt",
    query_sort = "<localleader>qs",
    query_properties = "<localleader>qp",
    -- R for rows: the page names that start the rows of LazyVim's pickers and the quickfix list.
    toggle_picker_names = "<leader>uR",
    -- W for whitespace: an empty line between blocks, as Logseq spaces them apart.
    toggle_block_gaps = "<leader>uW",
    -- O for outline, as in `iO`: document mode hides the outline's bullets, as Logseq's `t d` does.
    toggle_document_mode = "<leader>uO",
    -- [ for the brackets: the `[[` and `]]` around page links, as Logseq's `mod+c mod+b` does.
    toggle_brackets = "<leader>u[",
    -- V, as `\V` opens the live view: the browser follows the page you enter in Neovim.
    toggle_live_follow = "<leader>uV",
    image = "<localleader>i",
    -- Neovim's own `gx`, which also opens a PDF highlight's PDF at the highlight's page.
    open_link = "gx",
    asset = "<localleader>U",
    -- + - =: grow, shrink or reset the image under the cursor, as `<C-w>+ - =` resize windows.
    image_grow = "<localleader>+",
    image_shrink = "<localleader>-",
    image_reset = "<localleader>=",
    cards = "<localleader>f",
    -- v: view the page in a browser.
    preview = "<localleader>v",
    -- V: the live view, the same page drawn as you type, beside v for the saved file.
    live = "<localleader>V",
    -- m: move the block under the cursor, or the selected blocks, to another page.
    move = "<localleader>m",
    -- z zooms, as Vim's z keys fold: show only the block under the cursor, then Z to step back out.
    zoom_in = "<localleader>z",
    zoom_out = "<localleader>Z",
  },
  -- Fold by block, and close the blocks that write `collapsed:: true` when a page opens.
  fold = true,
  -- Show a referenced block's text in place of the reference, whose id shows on the cursor's line.
  inlay_hints = true,
  -- Show the block and children of each block embed under the embed, as Logseq does. `false` shows
  -- the block's first line after the embed instead, with the other inlay hints.
  embeds = true,
  -- Show what each `{{query}}` and `#+BEGIN_QUERY` matches under it, grouped by page with a count,
  -- as Logseq does. The lines are virtual: the cursor skips them and the file doesn't change.
  queries = true,
  -- Draw an empty line above each block, as Logseq's own view spaces its blocks apart. The lines
  -- are virtual: the cursor skips them and the file doesn't change.
  block_gaps = false,
  -- Logseq's document mode: hide each block's `- ` bullet, so a page reads as prose. The line
  -- under the cursor and a closed fold keep their bullets, and the file doesn't change. Needs
  -- `conceallevel` 1 or more, which LazyVim sets to 2. While it is on, Enter adds a line to the block
  -- and Shift+Enter starts a new block, unless `:shortcut/doc-mode-enter-for-new-block? true` is
  -- set in `logseq/config.edn`.
  document_mode = false,
  -- Show the `[[` and `]]` around page links. Unset, follow `:ui/show-brackets?` in the graph's
  -- `logseq/config.edn`, which shows them unless it is `false`, as Logseq does. Hidden brackets
  -- show on the cursor's line, and the file doesn't change.
  ---@type boolean?
  show_brackets = nil,
  -- Show the count of pages under a namespace page on its first line, and, on a line above each
  -- block that other blocks reference, how many blocks reference it.
  codelens = true,
  -- Show the page's full name on the window's top line (`winbar`), shortened from the front in a
  -- narrow window. A top line that another plugin set stays as it is.
  winbar = true,
  -- Start each row of a snacks.nvim picker or the quickfix list that points into a garden with the
  -- page's name, such as `Fruit/Citrus/Lemon`, in place of the file's path, and show the path in
  -- the preview's title. Rows for files outside a garden keep the format your config gives them.
  picker_names = true,
  -- Draw each linked image, such as `![photo](../assets/photo.png)`, under its link, as Logseq shows
  -- the image in place of the link. snacks.nvim's image module draws it, in a terminal that draws
  -- images, such as kitty, Ghostty, WezTerm or tmux with passthrough. Elsewhere the link stays text.
  images = true,
  -- The command that opens a PDF at a page for `gx` on a PDF highlight, such as
  -- `{ "zathura", "--page={page}", "{file}" }`. Unset, the plugin runs the system's PDF reader with
  -- its page flag when it knows the reader, such as Papers, Evince, zathura, Okular or sioyek.
  ---@type string[]?
  pdf_reader = nil,
  -- Draw Logseq's highlighted text in the colours Logseq uses.
  highlight = true,
  -- Draw a line through the first line of a DONE, CANCELED or CANCELLED block, as Logseq does.
  -- `false` removes the line in every Markdown buffer. Deprecated code in other languages keeps it.
  strikethrough = true,
  -- Save a Logseq page without LazyVim's Markdown formatters, which replace Logseq's tabs with
  -- spaces, and make LazyVim's `<leader>cf` format the page with `lsg lsp` alone.
  keep_format = true,
  -- Format a Logseq page with `lsg lsp` before each save: line up the columns of its tables and
  -- leave every other line as written. Works whatever `vim.b.autoformat` says.
  format = true,
  -- Logseq's outline keys: new blocks from Enter, Tab and Shift+Tab, Alt+j and Alt+k, and `gq`.
  editing = true,
  -- Turn off blink.cmp's Path source in a Logseq graph buffer, where the server completes asset links.
  hide_path_source = true,
  -- Turn off blink.cmp's Snippets source in a Logseq graph buffer, where Markdown snippets would
  -- take the Enter that starts a new block.
  hide_snippets_source = true,
  -- Turn off blink.cmp's Buffer source, and other sources that list plain words, in a Logseq graph
  -- buffer. Logseq completes only pages, tags and properties, and a word in the menu would take the
  -- Enter that starts a new block.
  hide_word_sources = true,
  -- Make the terminal's paste, such as Cmd-V, write a Markdown link when it puts a URL over
  -- selected text in a Logseq graph buffer, and `{{video url}}` or `{{twitter url}}` when it puts
  -- a video or tweet URL with nothing selected, as Logseq's paste does.
  paste_link = true,
  -- Keep Marksman and LazyVim's markdownlint linter out of Logseq graph buffers, where they
  -- report Logseq's own Markdown as errors. Markdown outside a Logseq graph keeps both.
  exclude_markdown_tools = true,
  -- What Neovim shows when it starts with no file inside a Logseq garden. "dashboard" adds the
  -- garden's entry points to LazyVim's dashboard: today's journal, a page, flashcards, the book and
  -- recent pages. "journal" opens today's journal in its place. "home" opens the graph's home page,
  -- as Logseq opens a graph: the page `:default-home` names, or the Journals view. `false` leaves
  -- the dashboard as LazyVim draws it.
  ---@type "dashboard"|"journal"|"home"|false
  start_screen = "dashboard",
  -- Once you open the live view with `\V`, show in the browser each page you enter in Neovim, by a
  -- link, a picker or any other buffer switch. When several Neovims share one `lsg lsp`, the
  -- browser follows the one that pressed `\V` last. The browser also marks the block under the
  -- cursor and scrolls to it when it is off screen, and a link you click in the browser opens its
  -- page in this Neovim.
  live_follow = true,
  -- Write a line to `lsg-stalls.log` in Neovim's log folder each time Neovim stops for a second or
  -- more while you type in a Logseq page, with the mode and memory at the time, and list those
  -- stalls in `:checkhealth lsg`. The first stall of two seconds or more also shows a warning.
  stall_log = true,
}

---@type lsg.Config
M.config = vim.deepcopy(M.defaults)

M.group = vim.api.nvim_create_augroup("lsg", { clear = true })

---@param opts? table
function M.setup(opts)
  if vim.fn.has("nvim-0.12") == 0 then
    vim.notify("lsg needs Neovim 0.12 or newer.", vim.log.levels.ERROR)
    return
  end
  M.config = vim.tbl_deep_extend("force", vim.deepcopy(M.defaults), opts or {})
  M.group = vim.api.nvim_create_augroup("lsg", { clear = true })
  require("lsg.release").resolve(M.config.cmd, function(cmd)
    M.config.cmd = cmd
    require("lsg.server").setup(M.config)
  end)
  if M.config.exclude_markdown_tools then
    require("lsg.exclude").marksman()
  end
  require("lsg.display").setup(M.config)
  require("lsg.embed").setup()
  require("lsg.query").setup()
  require("lsg.toggle").register()
  require("lsg.winbar").setup()
  require("lsg.dashboard").setup()
  require("lsg.recent").setup()
  if M.config.paste_link then
    require("lsg.link").wrap_paste(function(buf)
      return #vim.lsp.get_clients({ name = require("lsg.server").name, bufnr = buf }) > 0
    end)
  elseif require("lsg.link").wrapped_paste then
    require("lsg.link").paste_enabled = function()
      return false
    end
  end
  require("lsg.picker").setup()
  if M.config.stall_log then
    require("lsg.stall").setup(M.group, function(buf)
      return #vim.lsp.get_clients({ name = require("lsg.server").name, bufnr = buf }) > 0
    end)
  end
  if M.config.editing then
    local server = require("lsg.server")
    local function edit(buf)
      if vim.bo[buf].filetype == "markdown" and server.garden_root(buf) then
        require("lsg.outline").attach(buf)
      end
    end
    vim.api.nvim_create_autocmd("FileType", {
      group = M.group,
      pattern = "markdown",
      callback = function(args)
        edit(args.buf)
      end,
    })
    -- Buffers opened before `setup` ran, as when lazy.nvim loads the plugin late.
    for _, buf in ipairs(vim.api.nvim_list_bufs()) do
      if vim.api.nvim_buf_is_loaded(buf) then
        edit(buf)
      end
    end
  end
  vim.api.nvim_create_autocmd("BufEnter", {
    group = M.group,
    callback = function(args)
      require("lsg.live").follow(args.buf)
    end,
  })
  vim.api.nvim_create_autocmd({ "CursorMoved", "CursorMovedI" }, {
    group = M.group,
    callback = function(args)
      require("lsg.live").cursor(args.buf)
    end,
  })
  -- Another window on the same page can zoom another block, and the view follows it.
  vim.api.nvim_create_autocmd("WinEnter", {
    group = M.group,
    callback = function(args)
      require("lsg.live").zoom(args.buf)
    end,
  })
  vim.api.nvim_create_autocmd("VimLeavePre", {
    group = M.group,
    callback = function()
      require("lsg.preview").stop()
    end,
  })
  vim.api.nvim_create_autocmd("LspAttach", {
    group = M.group,
    callback = function(args)
      local client = vim.lsp.get_client_by_id(args.data.client_id)
      if client and client.name == require("lsg.server").name then
        require("lsg.keys").attach(client, args.buf, M.config.keys)
        require("lsg.toggle").attach(args.buf, M.config.keys)
        require("lsg.display").attach(client, args.buf, M.config)
        require("lsg.embed").attach(client, args.buf)
        require("lsg.query").attach(client, args.buf)
        require("lsg.gaps").attach(args.buf)
        require("lsg.document").attach(args.buf)
        require("lsg.brackets").attach(args.buf)
        require("lsg.format").attach(client, args.buf, M.config)
        require("lsg.winbar").attach(client, args.buf)
        require("lsg.picker").attach(client, args.buf)
        require("lsg.image").attach(args.buf, M.config)
        require("lsg.plugins").attach(client, args.buf)
        -- A file's client attaches after its BufEnter, so follow it here too.
        if args.buf == vim.api.nvim_get_current_buf() then
          require("lsg.live").follow(args.buf)
        end
      end
    end,
  })
  vim.api.nvim_create_autocmd("LspDetach", {
    group = M.group,
    callback = function(args)
      local client = vim.lsp.get_client_by_id(args.data.client_id)
      if client and client.name == require("lsg.server").name then
        require("lsg.plugins").detach(args.buf)
      end
    end,
  })
end

-- The folder that holds `logseq/config.edn` at or above the buffer or file, or nil. A config that
-- sets its own Marksman `root_dir` calls this to keep Marksman out of Logseq graphs.
---@param source? integer|string a buffer number (the current buffer when nil), or a file's path
---@return string?
function M.garden_root(source)
  return require("lsg.server").garden_root(source or vim.api.nvim_get_current_buf())
end

return M
