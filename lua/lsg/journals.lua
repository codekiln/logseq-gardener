-- `:Lsg journals`: Logseq's Journals view. A buffer shows today's journal and the ones before it,
-- newest first, each with its blocks and its linked references, each the whole block that names
-- the day with its children, and shows more as the end of the buffer comes into view, as Logseq
-- loads more when you scroll down. You write in each journal's lines, and `:w` saves each journal that changed to its own file, as LazyVim's grug-far.nvim
-- writes edited results back to their files. `<CR>` opens the journal or the referencing page at the
-- line under the cursor. `lsg lsp` answers completion, `K`, `gd` and `gr` in the view as in a page.
local server = require("lsg.server")
local pages_view = require("lsg.pages_view")

local M = {}

-- How many journals the view shows first, and how many more each time its end comes into view,
-- as Logseq's Journals view does.
M.first = 3
M.more = 7

-- The marks on each journal's title and on the first line after its text. They move with the
-- person's edits, so the view finds each journal's lines however many lines change.
local ns = vim.api.nvim_create_namespace("lsg_journals")

-- Each view by its buffer: the graph root, the client it asks, the journals it shows, whether older
-- ones follow, whether a request is out, whether the view needs drawing again from the start once
-- that request is answered, and for each journal what the view drew: its title line, its lines,
-- the lines after them up to the next journal (its linked references and the empty line before
-- the next title), the place each of those lines opens, and the ids of its two marks.
---@type table<integer, { root: string, client_id: integer, journals: table[], more: boolean, loading: boolean, stale: boolean, generation: integer, blocks: table[] }>
local views = {}

-- "1 Linked Reference" or "3 Linked References", as Logseq titles the list.
local function references_title(count)
  return ("%d Linked Reference%s"):format(count, count == 1 and "" or "s")
end

-- The text's lines, as Neovim holds them in a buffer.
local function text_lines(text)
  return vim.split(text:gsub("\r", ""):gsub("\n$", ""), "\n", { plain = true })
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

-- What the view draws for one journal. `last` leaves out the empty line before the next journal.
local function render(journal, last)
  local block = {
    journal = journal,
    title = "# " .. journal.title,
    body = {},
    tail = {},
    tail_places = {},
  }
  local text = journal.text:gsub("\r", ""):gsub("\n$", "")
  local template = type(journal.template) == "table" and journal.template.text or nil
  if template and text:match("^%s*$") then
    -- Logseq writes the default journal template into today's journal when it has no file or an
    -- empty one, so the view shows the template, and `:w` saves it.
    block.body = text_lines(template)
    block.template = true
  else
    -- Logseq shows an empty journal as one empty block.
    block.body = text == "" and { "-" } or text_lines(text)
  end
  local function add(line, place)
    table.insert(block.tail, line)
    table.insert(block.tail_places, place or false)
  end
  local references = journal.references or {}
  if #references > 0 then
    add("")
    add("## " .. references_title(#references), { journal = journal, line = 0 })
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
  if not last then
    add("")
  end
  return block
end

-- Draw the view's journals again. The view's own lines can't be undone, so `u` stops at the text
-- the view drew.
local function draw(bufnr)
  local view = views[bufnr]
  view.blocks = {}
  for index, journal in ipairs(view.journals) do
    table.insert(view.blocks, render(journal, index == #view.journals))
  end
  pages_view.draw(bufnr, ns, view)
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
  local generation = view.generation
  client:request("workspace/executeCommand", {
    command = "lsg.recentJournals",
    arguments = { { skip = skip, take = take } },
  }, function(err, result)
    view.loading = false
    if not vim.api.nvim_buf_is_valid(bufnr) or views[bufnr] ~= view then
      return
    end
    -- Drawing again would replace the edits the person has not saved.
    if vim.bo[bufnr].modified then
      view.stale = false
      return
    end
    -- A reply asked for before the last save shows the text from before it, so ask again.
    if view.stale or generation ~= view.generation then
      view.stale = false
      local more = skip > 0 and type(result) == "table" and #result.journals or 0
      request(bufnr, 0, math.max(#view.journals + more, M.first))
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
    pages_view.keep_cursors(bufnr, function()
      draw(bufnr)
    end)
    load_more(bufnr)
  end)
end

-- Show more journals when the end of the view is in a window, as Logseq loads more when you
-- scroll to the end of its Journals view. A view with unsaved edits waits for `:w`.
---@param bufnr integer
function load_more(bufnr)
  local view = views[bufnr]
  if not view or not view.more or view.loading or vim.bo[bufnr].modified then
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

-- Save each journal whose lines changed to its file, through the file's buffer, so `lsg lsp` and
-- format-on-save see the save as they would in the journal. Nothing is written when an edit landed
-- outside a journal's lines, or when a journal changed after the view drew it.
---@param bufnr integer
function M.write(bufnr)
  local view = views[bufnr]
  if not view then
    return
  end
  local bodies, row = pages_view.read(bufnr, ns, view)
  if not bodies then
    vim.notify(
      ("Line %d is a title, a linked reference or the line between two journals, and it changed. Move your text into a journal's lines, or undo the change, and save again. Nothing was saved."):format(
        row
      ),
      vim.log.levels.WARN
    )
    return
  end
  local writes = {}
  for index, block in ipairs(view.blocks) do
    local body = bodies[index]
    -- An empty journal shows as `-`. Text typed after it, as with `o`, replaces it, and a journal
    -- with no file whose lines are all gone gets no file.
    -- Today's template stands for the file Logseq would write, so it is saved even unchanged,
    -- unless every line of it is gone.
    local changed = not vim.deep_equal(body, block.body)
    if block.template then
      changed = #body > 0
    elseif block.journal.text:match("^%s*$") then
      if #body > 1 and body[1] == "-" then
        body = vim.list_slice(body, 2)
      end
      if #body == 0 and not block.journal.exists then
        body = block.body
      end
      changed = not vim.deep_equal(body, block.body)
    end
    if changed then
      local journal = block.journal
      table.insert(writes, {
        path = vim.uri_to_fname(journal.uri),
        name = journal.title,
        block = block,
        edits = {
          { first = 0, last = -1, shown = journal.exists and text_lines(journal.text) or { "" }, body = body },
        },
      })
    end
  end
  view.generation = view.generation + 1
  local problem = pages_view.save(writes)
  for _, write in ipairs(writes) do
    if write.lines then
      -- Keep the text as saved, after any format-on-save, so the next `:w` compares with it.
      write.block.journal.text = table.concat(write.lines, "\n") .. "\n"
      write.block.journal.exists = true
      write.block.journal.template = nil
      write.block.template = nil
      write.block.body = write.edits[1].body
    end
  end
  if problem and problem.changed then
    vim.notify(
      ("%s changed after the journals view showed it. Open it with <CR> to merge your edit, or undo it here and press \\ja to see the new text. Nothing was saved."):format(
        table.concat(problem.changed, ", ")
      ),
      vim.log.levels.WARN
    )
    return
  end
  if problem then
    vim.notify(
      ("Could not save %s: %s. The journals before it were saved; your edit is still in the view."):format(
        problem.failed,
        problem.err
      ),
      vim.log.levels.ERROR
    )
    return
  end
  -- Show what was saved, and ask the server again for the references the save changed.
  pages_view.keep_cursors(bufnr, function()
    draw(bufnr)
  end)
  vim.defer_fn(function()
    if views[bufnr] == view and vim.api.nvim_buf_is_valid(bufnr) then
      request(bufnr, 0, math.max(#view.journals, M.first))
    end
  end, 300)
end

-- The place the 1-based `line` of the view opens: its journal at that line, or for a linked
-- reference the referencing page at its line.
local function place_at(bufnr, line)
  local block, at, in_body = pages_view.block_at(bufnr, ns, views[bufnr], line)
  if not block then
    return
  end
  if in_body then
    local journal = block.journal
    return { journal = journal, line = journal.exists and math.max(line - 1 - at.title - 1, 0) or 0 }
  end
  return block.tail_places[line - 1 - at.stop + 1] or nil
end

-- The place of the line under the cursor in the Journals view `bufnr`, shown in the current window,
-- or nil on a line that opens nothing, such as a heading or a blank line.
---@param bufnr integer
function M.place_under_cursor(bufnr)
  return views[bufnr] and place_at(bufnr, vim.api.nvim_win_get_cursor(0)[1]) or nil
end

-- The file of the line under the cursor in the Journals view: its journal's file, or for a linked
-- reference the referencing page's file. Nil off the view, or on a journal with no file.
---@param bufnr integer
---@return string?
function M.file_at(bufnr)
  local place = M.place_under_cursor(bufnr)
  if not place or (place.journal and not place.journal.exists and not place.uri) then
    return nil
  end
  return vim.uri_to_fname(place.uri or place.journal.uri)
end

-- Open the place of the line under the cursor: the journal or the referencing page, at that
-- line. A journal with no file opens as `\jj` opens one, with the graph's template.
function M.follow()
  local bufnr = vim.api.nvim_get_current_buf()
  local view = views[bufnr]
  local place = view and place_at(bufnr, vim.api.nvim_win_get_cursor(0)[1])
  if not place then
    return
  end
  local client = vim.lsp.get_client_by_id(view.client_id)
  if place.journal and not place.journal.exists then
    require("lsg.commands").journal(place.journal.date, client)
    return
  end
  pages_view.open(place.uri or place.journal.uri, place.line, place.character, client)
end

-- Move the cursor to the title of the next journal, or with `backward` the one before, as `]j`
-- and `[j` step a day in a journal.
---@param backward boolean
function M.step(backward)
  local bufnr = vim.api.nvim_get_current_buf()
  if not views[bufnr] then
    return
  end
  local cursor = vim.api.nvim_win_get_cursor(0)[1] - 1
  local titles = vim.tbl_map(function(row)
    return row.title
  end, pages_view.layout(bufnr, ns, views[bufnr]))
  for _ = 1, vim.v.count1 do
    local found
    for i = backward and #titles or 1, backward and 1 or #titles, backward and -1 or 1 do
      if (backward and titles[i] < cursor) or (not backward and titles[i] > cursor) then
        found = titles[i]
        break
      end
    end
    if not found then
      break
    end
    cursor = found
  end
  vim.api.nvim_win_set_cursor(0, { cursor + 1, 0 })
end

local function set_keys(bufnr)
  local function map(lhs, rhs, desc)
    require("lsg.keymap").set("n", lhs, rhs, { buffer = bufnr, desc = desc, silent = true })
  end
  map("<CR>", M.follow, "Open this line's journal or page")
  map("]j", function()
    M.step(false)
  end, "Next journal")
  map("[j", function()
    M.step(true)
  end, "Previous journal")
end

-- Attach `lsg lsp` to the view, so completion, hover, go to definition and find references work in
-- it. Neovim starts no language server for a buffer with a `buftype`, and the server adds no page or
-- link for a buffer it holds no file for.
local function attach(bufnr, client)
  vim.lsp.buf_attach_client(bufnr, client.id)
end

-- Open the Journals view of the buffer's Logseq graph in the current window.
---@param client? vim.lsp.Client the graph's client, for a buffer no client is attached to
function M.open(client)
  client = client or server.client(0) or vim.lsp.get_clients({ name = server.name })[1]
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
      attach(bufnr, client)
      vim.api.nvim_win_set_buf(0, bufnr)
      return
    end
  end
  local bufnr = vim.api.nvim_create_buf(true, true)
  -- `:w` runs the view's own write, which saves each journal to its file, formatting it there.
  pages_view.setup_buffer(bufnr, "lsg://journals" .. root)
  views[bufnr] = {
    root = root,
    client_id = client.id,
    journals = {},
    more = false,
    loading = false,
    stale = false,
    generation = 0,
    blocks = {},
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
  -- Coming back from a journal you edited shows its new text, unless the view holds edits you
  -- have not saved.
  vim.api.nvim_create_autocmd("BufEnter", {
    group = group,
    buffer = bufnr,
    callback = function()
      set_keys(bufnr)
      local view = views[bufnr]
      if view and not vim.bo[bufnr].modified then
        request(bufnr, 0, math.max(#view.journals, M.first))
      end
    end,
  })
  vim.api.nvim_create_autocmd("BufWriteCmd", {
    group = group,
    buffer = bufnr,
    callback = function()
      M.write(bufnr)
    end,
  })
  -- lsg's `]j` for a journal comes as the language server attaches, after the view's, so set the
  -- view's keys again then, and each time you come back to the view.
  vim.api.nvim_create_autocmd("LspAttach", {
    group = group,
    buffer = bufnr,
    callback = function()
      set_keys(bufnr)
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
  if require("lsg").config.editing then
    require("lsg.outline").attach(bufnr)
  end
  vim.api.nvim_win_set_buf(0, bufnr)
  attach(bufnr, client)
  request(bufnr, 0, M.first)
end

return M
