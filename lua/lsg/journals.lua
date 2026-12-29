-- `:Lsg journals`: Logseq's Journals view. A read-only buffer shows today's journal and the ones
-- before it, newest first, each with its blocks and its linked references, and shows more as the
-- end of the buffer comes into view, as Logseq loads more when you scroll down. Each linked
-- reference is the whole block that names the day, with its children, under a line naming its
-- nearest parent blocks. `<CR>` and `gd`
-- open the journal or the referencing page at the line under the cursor, where you edit it with
-- the rest of `lsg`; coming back to the view shows the change.
local server = require("lsg.server")

local M = {}

-- How many journals the view shows first, and how many more each time its end comes into view,
-- as Logseq's Journals view does.
M.first = 3
M.more = 7

-- Each view by its buffer: the graph root, the client it asks, the journals it shows, whether older
-- ones follow, whether a request is out, whether the view needs drawing again from the start once
-- that request is answered, and for each line of the buffer the place it opens.
---@type table<integer, { root: string, client_id: integer, journals: table[], more: boolean, loading: boolean, stale: boolean, places: table[] }>
local views = {}

-- "1 Linked Reference" or "3 Linked References", as Logseq titles the list.
local function references_title(count)
  return ("%d Linked Reference%s"):format(count, count == 1 and "" or "s")
end

-- Add the lines of one linked reference: the breadcrumb of its nearest ancestors, unless it is
-- `previous`'s, as Logseq draws one breadcrumb over blocks with the same parent, then the block
-- that names the day and the children Logseq shows with it, each line opening its place in the
-- referencing page.
local function add_block(add, reference, previous)
  local function at(line)
    local place = { uri = reference.uri, line = line }
    if line == reference.range.start.line then
      place.character = reference.range.start.character
    end
    return place
  end
  local crumbs = reference.breadcrumb or {}
  local parent = #crumbs > 0 and crumbs[#crumbs].line
  local same_parent = previous
    and previous.uri == reference.uri
    and previous.breadcrumb
    and #previous.breadcrumb > 0
    and previous.breadcrumb[#previous.breadcrumb].line == parent
  if parent and not same_parent then
    local texts = {}
    if reference.more_ancestors then
      table.insert(texts, "…")
    end
    for _, crumb in ipairs(crumbs) do
      table.insert(texts, crumb.text)
    end
    add(table.concat(texts, " › "), at(crumbs[#crumbs].line))
  end
  if not reference.lines then
    -- A server before whole blocks sends only the line that names the day.
    add("- " .. reference.text, at(reference.range.start.line))
    return
  end
  for _, line in ipairs(reference.lines) do
    local indent = ("  "):rep(line.depth)
    if line.more then
      add(indent .. line.text, at(line.line))
    else
      add(indent .. (line.bullet and "- " or "  ") .. line.text, at(line.line))
    end
  end
end

-- The buffer's lines and the place each line opens, for `journals`.
local function render(journals)
  local lines, places = {}, {}
  local function add(line, place)
    table.insert(lines, line)
    table.insert(places, place or false)
  end
  for index, journal in ipairs(journals) do
    if index > 1 then
      add("")
    end
    local start = { journal = journal, line = 0 }
    add("# " .. journal.title, start)
    local text = journal.text:gsub("\r", ""):gsub("\n$", "")
    if text == "" then
      -- Logseq shows an empty journal as one empty block.
      add("-", start)
    else
      local line = 0
      for row in vim.gsplit(text, "\n", { plain = true }) do
        add(row, { journal = journal, line = line })
        line = line + 1
      end
    end
    local references = journal.references or {}
    if #references > 0 then
      add("")
      add("## " .. references_title(#references), start)
      local page, previous
      for _, reference in ipairs(references) do
        local name = reference.page ~= vim.NIL and reference.page or vim.uri_to_fname(reference.uri)
        if name ~= page then
          page = name
          add("### " .. name, { uri = reference.uri, line = reference.range.start.line })
        end
        add_block(add, reference, previous)
        previous = reference
      end
    end
  end
  return lines, places
end

local function draw(bufnr)
  local view = views[bufnr]
  local lines, places = render(view.journals)
  vim.bo[bufnr].modifiable = true
  vim.api.nvim_buf_set_lines(bufnr, 0, -1, false, lines)
  vim.bo[bufnr].modifiable = false
  vim.bo[bufnr].modified = false
  view.places = places
end

local load_more

-- Ask for `take` journals after the first `skip`, and put them in the view: in place of the
-- journals it shows when `skip` is 0, after them otherwise.
local function request(bufnr, skip, take)
  local view = views[bufnr]
  if not view then
    return
  end
  if view.loading then
    -- Draw the whole view again once the request that is out comes back.
    view.stale = view.stale or skip == 0
    return
  end
  local client = vim.lsp.get_client_by_id(view.client_id)
  if not client then
    vim.notify("lsg lsp has stopped. Open a page of the graph and press \\ja again.", vim.log.levels.WARN)
    return
  end
  view.loading = true
  client:request("workspace/executeCommand", {
    command = "lsg.recentJournals",
    arguments = { { skip = skip, take = take } },
  }, function(err, result)
    view.loading = false
    if not vim.api.nvim_buf_is_valid(bufnr) or views[bufnr] ~= view then
      return
    end
    if view.stale then
      view.stale = false
      request(bufnr, 0, math.max(#view.journals + (skip > 0 and #result.journals or 0), M.first))
      return
    end
    if err or not result or result == vim.NIL then
      vim.notify(err and err.message or "lsg lsp sent no journals", vim.log.levels.WARN)
      return
    end
    if skip == 0 then
      view.journals = result.journals
    else
      vim.list_extend(view.journals, result.journals)
    end
    view.more = result.more
    -- Keep each window's cursor on its line when the view is drawn again.
    local cursors = {}
    for _, win in ipairs(vim.fn.win_findbuf(bufnr)) do
      cursors[win] = vim.api.nvim_win_get_cursor(win)
    end
    draw(bufnr)
    local count = vim.api.nvim_buf_line_count(bufnr)
    for win, cursor in pairs(cursors) do
      pcall(vim.api.nvim_win_set_cursor, win, { math.min(cursor[1], count), cursor[2] })
    end
    load_more(bufnr)
  end)
end

-- Show more journals when the end of the view is in a window, as Logseq loads more when you
-- scroll to the end of its Journals view.
---@param bufnr integer
function load_more(bufnr)
  local view = views[bufnr]
  if not view or not view.more or view.loading then
    return
  end
  local count = vim.api.nvim_buf_line_count(bufnr)
  for _, win in ipairs(vim.fn.win_findbuf(bufnr)) do
    if vim.fn.line("w$", win) >= count then
      request(bufnr, #view.journals, M.more)
      return
    end
  end
end

-- Open the place of the line under the cursor: the journal or the referencing page, at that
-- line. A journal with no file opens as `\jj` opens one, with the graph's template.
function M.follow()
  local bufnr = vim.api.nvim_get_current_buf()
  local view = views[bufnr]
  local place = view and view.places[vim.api.nvim_win_get_cursor(0)[1]]
  if not place then
    return
  end
  local client = vim.lsp.get_client_by_id(view.client_id)
  if place.journal and not place.journal.exists then
    require("lsg.commands").journal(place.journal.date, client)
    return
  end
  local uri = place.uri or place.journal.uri
  vim.cmd.edit(vim.fn.fnameescape(vim.uri_to_fname(uri)))
  local target = vim.api.nvim_get_current_buf()
  local line = math.min(place.line + 1, vim.api.nvim_buf_line_count(target))
  local col = 0
  if place.character then
    -- The server counts the column in the position encoding it agreed on, and Neovim in bytes.
    local text = vim.api.nvim_buf_get_lines(target, line - 1, line, false)[1] or ""
    local encoding = client and client.offset_encoding or "utf-16"
    col = math.min(vim.str_byteindex(text, encoding, place.character, false), #text)
  end
  vim.api.nvim_win_set_cursor(0, { line, col })
end

-- Move the cursor to the title of the next journal, or with `backward` the one before, as `]j`
-- and `[j` step a day in a journal.
---@param backward boolean
function M.step(backward)
  local flags = backward and "bW" or "W"
  for _ = 1, vim.v.count1 do
    if vim.fn.search("^# ", flags) == 0 then
      break
    end
  end
end

local function set_keys(bufnr)
  local function map(lhs, rhs, desc)
    vim.keymap.set("n", lhs, rhs, { buffer = bufnr, desc = desc, silent = true })
  end
  map("<CR>", M.follow, "Open this line's journal or page")
  map("gd", M.follow, "Open this line's journal or page")
  map("]j", function()
    M.step(false)
  end, "Next journal")
  map("[j", function()
    M.step(true)
  end, "Previous journal")
end

-- Open the Journals view of the buffer's Logseq graph in the current window.
function M.open()
  local client = server.client(0) or vim.lsp.get_clients({ name = server.name })[1]
  if not client then
    vim.notify("lsg lsp is not running. Open a page of a Logseq graph first.", vim.log.levels.WARN)
    return
  end
  if not server.offers(client, "lsg.recentJournals") then
    vim.notify("The running lsg lacks lsg.recentJournals. Update lsg to use this command.", vim.log.levels.WARN)
    return
  end
  local root = client.root_dir or vim.fn.getcwd()
  for bufnr, view in pairs(views) do
    if view.root == root and vim.api.nvim_buf_is_valid(bufnr) then
      -- After `lsg lsp` restarts, the view asks the new client.
      view.client_id = client.id
      vim.api.nvim_win_set_buf(0, bufnr)
      return
    end
  end
  local bufnr = vim.api.nvim_create_buf(true, true)
  -- Neovim starts no language server for a buffer with a `buftype`, so set it before the
  -- filetype.
  vim.bo[bufnr].buftype = "nofile"
  vim.bo[bufnr].bufhidden = "hide"
  vim.bo[bufnr].swapfile = false
  vim.api.nvim_buf_set_name(bufnr, "lsg://journals" .. root)
  vim.bo[bufnr].filetype = "markdown"
  vim.bo[bufnr].modifiable = false
  views[bufnr] = {
    root = root,
    client_id = client.id,
    journals = {},
    more = false,
    loading = false,
    stale = false,
    places = {},
  }
  set_keys(bufnr)
  local group = vim.api.nvim_create_augroup("lsg_journals_" .. bufnr, { clear = true })
  vim.api.nvim_create_autocmd({ "CursorMoved", "WinScrolled", "WinResized" }, {
    group = group,
    buffer = bufnr,
    callback = function()
      load_more(bufnr)
    end,
  })
  -- Coming back from a journal you edited shows its new text.
  vim.api.nvim_create_autocmd("BufEnter", {
    group = group,
    buffer = bufnr,
    callback = function()
      local view = views[bufnr]
      if view and #view.journals > 0 then
        request(bufnr, 0, #view.journals)
      end
    end,
  })
  vim.api.nvim_create_autocmd("BufWipeout", {
    group = group,
    buffer = bufnr,
    callback = function()
      views[bufnr] = nil
      pcall(vim.api.nvim_del_augroup_by_id, group)
    end,
  })
  vim.api.nvim_win_set_buf(0, bufnr)
  request(bufnr, 0, M.first)
end

return M
