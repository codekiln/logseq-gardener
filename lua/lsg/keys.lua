-- The default keys, set in each buffer the `lsg lsp` client attaches to.
local server = require("lsg.server")

local M = {}

local function cmd(text)
  return "<cmd>" .. text .. "<cr>"
end

-- Each action: its modes, what it runs, its which-key description, and the server command it
-- needs.
M.actions = {
  journal_today = { "n", cmd("Lsg journal today"), "Today's journal", "lsg.openJournal" },
  journal_tomorrow = { "n", cmd("Lsg journal tomorrow"), "Tomorrow's journal", "lsg.openJournal" },
  journal_yesterday = { "n", cmd("Lsg journal yesterday"), "Yesterday's journal", "lsg.openJournal" },
  journal_next = { "n", cmd("Lsg journal next"), "Next journal", "lsg.openJournal" },
  journal_previous = { "n", cmd("Lsg journal previous"), "Previous journal", "lsg.openJournal" },
  -- Types `:Lsg page ` and leaves the name to the command line, which completes it.
  page = {
    "n",
    function()
      require("lsg.window").leave_lesson()
      vim.api.nvim_feedkeys(":Lsg page ", "n", false)
    end,
    "Open or create a page",
    "lsg.openPage",
  },
  page_beside = {
    "n",
    function()
      require("lsg.commands").page_beside()
    end,
    "Page beside this one",
    "lsg.pageNames",
  },
  -- Reads the recent files itself, so it needs no server command.
  recent = { "n", cmd("Lsg recent"), "Recent pages" },
  hierarchy = { "n", cmd("Lsg hierarchy"), "Pages above and under this page", "lsg.namespace" },
  graph = { "n", cmd("Lsg graph"), "Pages linked to and from this page", "lsg.pageGraph" },
  graph_journals = { "n", cmd("Lsg graph journals"), "Linked pages with journals", "lsg.pageGraph" },
  favorites = { "n", cmd("Lsg favorites"), "Favorites, and add or remove this page", "lsg.favorites" },
  delete_page = { "n", cmd("Lsg delete"), "Delete this page", "lsg.deletePage" },
  favorite_toggle = { "n", cmd("Lsg favorites toggle"), "Add or remove this page in favorites", "lsg.toggleFavorite" },
  name = { "n", cmd("Lsg name"), "Copy page name", "lsg.namespace" },
  -- The page's file outside Neovim. These read the buffer's file, so they need no server command.
  path = { "n", cmd("Lsg path"), "Copy file path" },
  open_file = { "n", cmd("Lsg open"), "Open file in its app" },
  open_folder = { "n", cmd("Lsg open folder"), "Show file in its folder" },
  -- With a count, searches the namespace that many levels above the page. On a journal, searches
  -- its month, and with a count its year or every journal.
  search = {
    "n",
    function()
      require("lsg.commands").search(nil, vim.v.count)
    end,
    "Search this namespace or month",
    "lsg.namespaceFiles",
  },
  blocks = { "n", cmd("Lsg blocks"), "Search all blocks", "lsg.searchBlocks" },
  unlinked = { "n", cmd("Lsg unlinked"), "Unlinked references", "lsg.unlinkedReferences" },
  linked = { "n", cmd("Lsg linked"), "Linked references, to edit", "lsg.linkedReferences" },
  scheduled = { "n", cmd("Lsg scheduled"), "Scheduled and deadline", "lsg.scheduledDeadlines" },
  now_next = { "n", cmd("Lsg now"), "Today's queries (NOW, NEXT)", "lsg.nowAndNext" },
  journals = { "n", cmd("Lsg journals"), "All journals, newest first", "lsg.recentJournals" },
  home = { "n", cmd("Lsg home"), "Home page (default-home)", "lsg.home" },
  -- In visual mode, one reference or embed for each selected block.
  ref = { { "n", "x" }, ":Lsg ref<cr>", "Copy block reference", "lsg.blockReference" },
  embed = { { "n", "x" }, ":Lsg embed<cr>", "Copy block embed", "lsg.blockReference" },
  -- The server plans these as code actions, so they need no server command.
  replace_text = { "n", cmd("Lsg replace text"), "Replace block reference with its text" },
  replace_embed = { "n", cmd("Lsg replace embed"), "Replace block reference with an embed" },
  task = { { "n", "x" }, ":Lsg task<cr>", "Next task state (TODO/LATER, DOING/NOW, DONE)", "lsg.cycleTask" },
  done = { { "n", "x" }, ":Lsg done<cr>", "Check or uncheck task (DONE)", "lsg.toggleTaskDone" },
  switch = { { "n", "x" }, ":Lsg switch<cr>", "Switch task started (TODO/DOING, LATER/NOW)", "lsg.switchTask" },
  priority_a = { { "n", "x" }, ":Lsg priority A<cr>", "Priority A", "lsg.setPriority" },
  priority_b = { { "n", "x" }, ":Lsg priority B<cr>", "Priority B", "lsg.setPriority" },
  priority_c = { { "n", "x" }, ":Lsg priority C<cr>", "Priority C", "lsg.setPriority" },
  heading = {
    { "n", "x" },
    function()
      require("lsg.commands").heading_key()
    end,
    "Set heading (a count of 1-6 sets that level)",
    "lsg.setHeading",
  },
  -- n for number: in visual mode, every selected block.
  number_list = { { "n", "x" }, ":Lsg number<cr>", "Number list on or off", "lsg.toggleNumberList" },
  -- The Logseq link under the cursor. These use the server's standard requests, so they need no
  -- server command.
  link_inside = {
    { "o", "x" },
    function()
      require("lsg.link").select(false)
    end,
    "Link name",
  },
  link_around = {
    { "o", "x" },
    function()
      require("lsg.link").select(true)
    end,
    "Link",
  },
  -- The Logseq block under the cursor, linewise. The outline needs no server command.
  block_inside = {
    { "o", "x" },
    function()
      require("lsg.outline").select_block(false)
    end,
    "Block",
  },
  block_around = {
    { "o", "x" },
    function()
      require("lsg.outline").select_block(true)
    end,
    "Block with children",
  },
  -- `]r` and `[r`: the next and previous reference, as `]d` steps to the next diagnostic.
  link_next = {
    { "n", "x" },
    function()
      require("lsg.link").step(true)
    end,
    "Next link",
    "lsg.links",
  },
  link_previous = {
    { "n", "x" },
    function()
      require("lsg.link").step(false)
    end,
    "Previous link",
    "lsg.links",
  },
  copy_link = {
    "n",
    function()
      require("lsg.link").copy()
    end,
    "Copy link reference",
  },
  link_menu = {
    "n",
    function()
      require("lsg.link").menu()
    end,
    "Link actions",
  },
  -- A click on a link opens it. A mouse key, so it has no which-key group.
  link_click = {
    "n",
    function()
      require("lsg.link").click()
    end,
    "Open the clicked link",
  },
  -- Writes a Markdown link from the selection, as Logseq's `mod+l` does. `:` adds the `'<,'>`.
  link_selection = { "x", ":Lsg link<cr>", "Link the selection" },
  link_split = { "n", cmd("Lsg split"), "Open link in a split beside" },
  -- Logseq's `mod+b`, `mod+i`, `mod+shift+h` and `mod+shift+s` on the selection. `:` adds the `'<,'>`.
  bold = { "x", ":Lsg bold<cr>", "Bold the selection" },
  italic = { "x", ":Lsg italic<cr>", "Italicize the selection" },
  highlight = { "x", ":Lsg highlight<cr>", "Highlight the selection" },
  strike = { "x", ":Lsg strike<cr>", "Strike through the selection" },
  -- Vim's visual `p` and `P`, which write a link when Logseq's paste would and otherwise run the
  -- key's own mapping, such as yanky.nvim's.
  paste = {
    "x",
    function()
      require("lsg.link").put("p")
    end,
    "Put (a URL over text makes a link)",
  },
  paste_before = {
    "x",
    function()
      require("lsg.link").put("P")
    end,
    "Put without yanking (a URL over text makes a link)",
  },
  -- The `<LeftMouse>` first puts the cursor where the Shift-click landed, in place of Neovim's own
  -- Shift-click, which extends a selection.
  link_shift_click = {
    "n",
    "<LeftMouse><cmd>lua require('lsg.link').shift_click()<cr>",
    "Open the Shift-clicked link in a split",
  },
  -- Neovim's own `gx`, with a PDF highlight's link opening the PDF at its page.
  open_link = {
    "n",
    function()
      require("lsg.pdf").gx()
    end,
    "Open the link under the cursor (a PDF highlight at its page)",
  },
  image = { "n", cmd("Lsg image"), "Paste clipboard image", "lsg.assetLink" },
  -- U: Upload an asset, Logseq's name for the command. Types `:Lsg asset ` so the path completes.
  asset = {
    "n",
    function()
      require("lsg.commands").asset_key()
    end,
    "Upload an asset (any file to assets/)",
    "lsg.addAsset",
  },
  -- + - =: the image under the cursor, as Vim's CTRL-W + - = resize windows. A count repeats + and -.
  image_grow = {
    "n",
    function()
      require("lsg.image").resize("+", vim.v.count1)
    end,
    "Grow image",
    "lsg.resizeImage",
  },
  image_shrink = {
    "n",
    function()
      require("lsg.image").resize("-", vim.v.count1)
    end,
    "Shrink image",
    "lsg.resizeImage",
  },
  image_reset = {
    "n",
    function()
      require("lsg.image").resize("=")
    end,
    "Image at its own size",
    "lsg.resizeImage",
  },
  -- f: flashcards, as Logseq's own `g f` goes to the flashcards.
  cards = { "n", cmd("Lsg cards"), "Review flashcards", "lsg.cardDecks" },
  -- `lsg preview` serves the page, so the key needs no server command.
  preview = { "n", cmd("Lsg preview"), "View page in browser" },
  live = { "n", cmd("Lsg live"), "Live view in browser", "lsg.liveView" },
  -- m: move. Types `:Lsg move ` so the page name completes, as the `page` key does.
  move = {
    { "n", "x" },
    function()
      require("lsg.commands").move_key()
    end,
    "Move block to page",
    "lsg.moveBlocks",
  },
  zoom_in = { "n", cmd("Lsg zoom"), "Zoom into block" },
  -- On a query's line, a picker of its results; elsewhere Vim's own Enter.
  query_results = {
    "n",
    function()
      require("lsg.query").follow()
    end,
    "Open a result of the query",
  },
  zoom_out = { "n", cmd("Lsg zoom out"), "Zoom out of block" },
  query_edit = { "n", cmd("Lsg query edit"), "Query: edit results", "lsg.queryResults" },
  query_table = { "n", cmd("Lsg query table"), "Query: table or list", "lsg.queryTable" },
  query_sort = { "n", cmd("Lsg query sort"), "Query: sort table by a column", "lsg.queryTable" },
  query_properties = { "n", cmd("Lsg query properties"), "Query: show or hide a column", "lsg.queryTable" },
}

---@param client vim.lsp.Client
---@param bufnr integer
---@param keys table<string, string|false>
function M.attach(client, bufnr, keys)
  for action, lhs in pairs(keys) do
    local spec = M.actions[action]
    -- A view that maps Enter itself, such as the Journals view, keeps its own.
    local taken = false
    if action == "query_results" then
      local key = vim.keycode(lhs)
      for _, map in ipairs(vim.api.nvim_buf_get_keymap(bufnr, "n")) do
        taken = taken or (vim.keycode(map.lhs) == key and map.desc ~= require("lsg.keymap").desc(spec[3]))
      end
    end
    if spec and lhs and not taken and (not spec[4] or server.offers(client, spec[4])) then
      require("lsg.keymap").set(spec[1], lhs, spec[2], { buffer = bufnr, desc = spec[3], silent = true })
    end
  end
  local ok, wk = pcall(require, "which-key")
  if ok and wk.add then
    wk.add({
      { "<localleader>", group = "logseq", buffer = bufnr },
      { "<localleader>j", group = "journal", buffer = bufnr },
      { "<localleader>y", group = "copy", buffer = bufnr },
      { "<localleader>r", group = "replace", buffer = bufnr },
      { "<localleader>q", group = "query", buffer = bufnr },
      { "<localleader>f", group = "format", mode = "x", buffer = bufnr },
    })
  end
end

return M
