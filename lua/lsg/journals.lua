-- `:Lsg journals`: Logseq's Journals view. A buffer shows today's journal and the ones before it,
-- newest first, each with its blocks and its linked references, each the whole block that names
-- the day with its children, and shows more as the end of the buffer comes into view, as Logseq
-- loads more when you scroll down. You write in each journal's lines, and `:w` saves each journal that changed to its own file, as LazyVim's grug-far.nvim
-- writes edited results back to their files. `<CR>` opens the journal or the referencing page at the
-- line under the cursor. `lsg lsp` answers completion, `K`, `gd` and `gr` in the view as in a page.
local server = require("lsg.server")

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
  -- Logseq shows an empty journal as one empty block.
  block.body = text == "" and { "-" } or text_lines(text)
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

-- Replace the buffer's lines with `journals`. The view's own lines can't be undone, so `u` stops
-- at the text the view drew.
local function draw(bufnr)
  local view = views[bufnr]
  local lines = {}
  view.blocks = {}
  for index, journal in ipairs(view.journals) do
    local block = render(journal, index == #view.journals)
    block.row = #lines
    table.insert(lines, block.title)
    vim.list_extend(lines, block.body)
    block.stop_row = #block.tail > 0 and #lines or nil
    vim.list_extend(lines, block.tail)
    table.insert(view.blocks, block)
  end
  local undolevels = vim.bo[bufnr].undolevels
  vim.bo[bufnr].undolevels = -1
  vim.api.nvim_buf_set_lines(bufnr, 0, -1, false, lines)
  vim.bo[bufnr].undolevels = undolevels
  vim.bo[bufnr].modified = false
  vim.api.nvim_buf_clear_namespace(bufnr, ns, 0, -1)
  -- A title's mark stays on its row when the line is replaced, as with `cc`. The mark after a
  -- journal's text moves down when a line is put above it, as with `:put`, so the new line joins
  -- the journal.
  for _, block in ipairs(view.blocks) do
    block.title_mark = vim.api.nvim_buf_set_extmark(bufnr, ns, block.row, 0, { right_gravity = false })
    block.stop_mark = block.stop_row and vim.api.nvim_buf_set_extmark(bufnr, ns, block.stop_row, 0, {}) or nil
  end
end

-- Where each journal is now: its title's row, the row after its lines and the row after the lines
-- that follow them, all counted from 0.
local function layout(bufnr)
  local view = views[bufnr]
  local count = vim.api.nvim_buf_line_count(bufnr)
  local rows = {}
  for index, block in ipairs(view.blocks) do
    local title = vim.api.nvim_buf_get_extmark_by_id(bufnr, ns, block.title_mark, {})[1]
    rows[index] = { title = title }
  end
  for index, block in ipairs(view.blocks) do
    local finish = rows[index + 1] and rows[index + 1].title or count
    rows[index].finish = finish
    rows[index].stop = block.stop_mark and vim.api.nvim_buf_get_extmark_by_id(bufnr, ns, block.stop_mark, {})[1]
      or finish
  end
  return rows
end

-- Each journal's lines as the person left them, or nil and the 1-based row of the first line an
-- edit changed outside a journal's lines: a title, a linked reference or the empty line between two
-- journals.
local function read(bufnr)
  local view = views[bufnr]
  local rows = layout(bufnr)
  local function get(first, last)
    return vim.api.nvim_buf_get_lines(bufnr, first, last, false)
  end
  if #view.blocks > 0 and rows[1].title ~= 0 then
    return nil, 1
  end
  local bodies = {}
  for index, block in ipairs(view.blocks) do
    local row = rows[index]
    if not (row.title < row.stop and row.stop <= row.finish) then
      return nil, row.title + 1
    end
    if get(row.title, row.title + 1)[1] ~= block.title then
      return nil, row.title + 1
    end
    local tail = get(row.stop, row.finish)
    for i = 1, math.max(#tail, #block.tail) do
      if tail[i] ~= block.tail[i] then
        return nil, row.stop + math.min(i, #tail + 1)
      end
    end
    bodies[index] = get(row.title + 1, row.stop)
  end
  return bodies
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
  local bodies, row = read(bufnr)
  if not bodies then
    vim.notify(
      ("Line %d is a title, a linked reference or the line between two journals, and it changed. Move your text into a journal's lines, or undo the change, and save again. Nothing was saved."):format(
        row
      ),
      vim.log.levels.WARN
    )
    return
  end
  local writes, changed_elsewhere = {}, {}
  for index, block in ipairs(view.blocks) do
    local body = bodies[index]
    -- An empty journal shows as `-`. Text typed after it, as with `o`, replaces it, and a journal
    -- with no file whose lines are all gone gets no file.
    if block.journal.text:match("^%s*$") then
      if #body > 1 and body[1] == "-" then
        body = vim.list_slice(body, 2)
        bodies[index] = body
      end
      if #body == 0 and not block.journal.exists then
        body = block.body
        bodies[index] = body
      end
    end
    if not vim.deep_equal(body, block.body) then
      local journal = block.journal
      local path = vim.uri_to_fname(journal.uri)
      local existed = vim.fn.bufexists(path) == 1
      local file = vim.fn.bufadd(path)
      local loaded = vim.api.nvim_buf_is_loaded(file)
      if not loaded then
        vim.fn.bufload(file)
      end
      local shown = journal.exists and text_lines(journal.text) or { "" }
      local write =
        { file = file, body = body, existed = existed, loaded = loaded, title = journal.title, block = block }
      table.insert(writes, write)
      local lines = vim.api.nvim_buf_get_lines(file, 0, -1, false)
      -- A buffer with no unsaved change must also match its file, which another program may have
      -- changed since Neovim read it.
      local on_disk = vim.uv.fs_stat(path) and vim.fn.readfile(path) or { "" }
      if not vim.deep_equal(lines, shown) or (not vim.bo[file].modified and not vim.deep_equal(on_disk, lines)) then
        table.insert(changed_elsewhere, journal.title)
      end
    end
  end
  -- Close each buffer the view loaded only to save, as it was before.
  local function close(write)
    if not write.loaded and #vim.fn.win_findbuf(write.file) == 0 then
      pcall(vim.api.nvim_buf_delete, write.file, { unload = write.existed })
    end
  end
  if #changed_elsewhere > 0 then
    for _, write in ipairs(writes) do
      close(write)
    end
    vim.notify(
      ("%s changed after the journals view showed it. Open it with <CR> to merge your edit, or undo it here and press \\ja to see the new text. Nothing was saved."):format(
        table.concat(changed_elsewhere, ", ")
      ),
      vim.log.levels.WARN
    )
    return
  end
  view.generation = view.generation + 1
  for _, write in ipairs(writes) do
    local before = vim.api.nvim_buf_get_lines(write.file, 0, -1, false)
    vim.api.nvim_buf_set_lines(write.file, 0, -1, false, write.body)
    local ok, err = pcall(vim.api.nvim_buf_call, write.file, function()
      vim.cmd("silent keepalt write ++p")
    end)
    if not ok then
      -- Put the journal's buffer back as it was. The journals saved before it now match the view, so
      -- the next `:w` saves the rest.
      vim.api.nvim_buf_set_lines(write.file, 0, -1, false, before)
      vim.bo[write.file].modified = write.loaded and vim.bo[write.file].modified or false
      close(write)
      vim.notify(
        ("Could not save %s: %s. The journals before it were saved; your edit is still in the view."):format(
          write.title,
          err
        ),
        vim.log.levels.ERROR
      )
      return
    end
    -- Keep the text as saved, after any format-on-save, so the next `:w` compares with it.
    local block = write.block
    block.journal.text = table.concat(vim.api.nvim_buf_get_lines(write.file, 0, -1, false), "\n") .. "\n"
    block.journal.exists = true
    block.body = write.body
    close(write)
  end
  -- Show what was saved, and ask the server again for the references the save changed.
  local cursors = {}
  for _, win in ipairs(vim.fn.win_findbuf(bufnr)) do
    cursors[win] = vim.api.nvim_win_get_cursor(win)
  end
  draw(bufnr)
  for win, cursor in pairs(cursors) do
    pcall(vim.api.nvim_win_set_cursor, win, { math.min(cursor[1], vim.api.nvim_buf_line_count(bufnr)), cursor[2] })
  end
  vim.defer_fn(function()
    if views[bufnr] == view and vim.api.nvim_buf_is_valid(bufnr) then
      request(bufnr, 0, math.max(#view.journals, M.first))
    end
  end, 300)
end

-- The place the 1-based `line` of the view opens: its journal at that line, or for a linked
-- reference the referencing page at its line.
local function place_at(bufnr, line)
  local view = views[bufnr]
  local row = line - 1
  local rows = layout(bufnr)
  for index, block in ipairs(view.blocks) do
    local at = rows[index]
    if row >= at.title and row < at.finish then
      if row < at.stop then
        local journal = block.journal
        return { journal = journal, line = journal.exists and math.max(row - at.title - 1, 0) or 0 }
      end
      return block.tail_places[row - at.stop + 1] or nil
    end
  end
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
  local bufnr = vim.api.nvim_get_current_buf()
  if not views[bufnr] then
    return
  end
  local cursor = vim.api.nvim_win_get_cursor(0)[1] - 1
  local titles = vim.tbl_map(function(row)
    return row.title
  end, layout(bufnr))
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
    vim.keymap.set("n", lhs, rhs, { buffer = bufnr, desc = desc, silent = true })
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

-- Draw snacks.nvim's indent guides in the view, as LazyVim draws them in a page. Logseq 0.10.15
-- draws a journal in its Journals view with the same component as a page, the children's left
-- border included (https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L24).
-- snacks.nvim draws guides only in a buffer whose `buftype` is empty, and the view's is `acwrite`,
-- so the view asks snacks.nvim to draw each of its windows while the guides are on. The highlight
-- of the scope under the cursor stays off: snacks.nvim tracks scopes only where `buftype` is empty.
local guides = vim.api.nvim_create_namespace("lsg_journals_guides")
vim.api.nvim_set_decoration_provider(guides, {
  on_win = function(_, win, buf, top, bottom)
    if not views[buf] then
      return false
    end
    local indent = package.loaded["snacks.indent"]
    if
      indent
      and indent.enabled
      and type(indent.on_win) == "function"
      and vim.g.snacks_indent ~= false
      and vim.b[buf].snacks_indent ~= false
    then
      pcall(indent.on_win, win, buf, top + 1, bottom + 1)
    end
    return false
  end,
})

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
  -- `:w` runs the view's own write, which saves each journal to its file.
  vim.bo[bufnr].buftype = "acwrite"
  vim.bo[bufnr].bufhidden = "hide"
  vim.bo[bufnr].swapfile = false
  vim.api.nvim_buf_set_name(bufnr, "lsg://journals" .. root)
  vim.bo[bufnr].filetype = "markdown"
  -- Each journal is formatted as it is saved, through its own buffer.
  vim.b[bufnr].autoformat = false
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
