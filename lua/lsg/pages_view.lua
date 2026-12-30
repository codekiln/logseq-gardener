-- A view of several pages, or parts of pages, one after another in one buffer, where you write
-- in each part's lines and `:w` saves each page you changed to its own file, as LazyVim's
-- grug-far.nvim writes edited results back. The Journals view (`lsg.journals`) and the view of a
-- query's results (`lsg.query_edit`) are built on it.
--
-- A view is a table with `blocks`, each part in order: a `title` line, its `body` lines, which you
-- edit, and `tail` lines after them, which you don't, such as linked references. `head` lines
-- before the first part are fixed too. The view keeps marks on each title and after each body, so
-- it finds each part's lines however many lines change.
local M = {}

-- Replace the buffer's lines with the view's parts. The view's own lines can't be undone, so `u`
-- stops at the text the view drew.
---@param bufnr integer
---@param ns integer the namespace of the view's marks
---@param view { head?: string[], blocks: table[] }
function M.draw(bufnr, ns, view)
  local lines = vim.list_extend({}, view.head or {})
  for _, block in ipairs(view.blocks) do
    block.row = #lines
    table.insert(lines, block.title)
    vim.list_extend(lines, block.body)
    block.stop_row = #block.tail > 0 and #lines or nil
    vim.list_extend(lines, block.tail)
  end
  local undolevels = vim.bo[bufnr].undolevels
  vim.bo[bufnr].undolevels = -1
  vim.api.nvim_buf_set_lines(bufnr, 0, -1, false, lines)
  vim.bo[bufnr].undolevels = undolevels
  vim.bo[bufnr].modified = false
  vim.api.nvim_buf_clear_namespace(bufnr, ns, 0, -1)
  -- A title's mark stays on its row when the line is replaced, as with `cc`. The mark after a
  -- part's lines moves down when a line is put above it, as with `:put`, so the new line joins
  -- the part.
  for _, block in ipairs(view.blocks) do
    block.title_mark = vim.api.nvim_buf_set_extmark(bufnr, ns, block.row, 0, { right_gravity = false })
    block.stop_mark = block.stop_row and vim.api.nvim_buf_set_extmark(bufnr, ns, block.stop_row, 0, {}) or nil
  end
end

-- Where each part is now: its title's row, the row after its lines and the row after the lines
-- that follow them, all counted from 0.
function M.layout(bufnr, ns, view)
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

-- Each part's lines as the person left them, or nil and the 1-based row of the first line an
-- edit changed outside a part's lines: a heading line, a title or a line after a part.
function M.read(bufnr, ns, view)
  local rows = M.layout(bufnr, ns, view)
  local function get(first, last)
    return vim.api.nvim_buf_get_lines(bufnr, first, last, false)
  end
  local head = view.head or {}
  if #view.blocks > 0 and rows[1].title ~= #head then
    return nil, 1
  end
  -- With no parts, the buffer holds the heading lines and nothing after them.
  if #view.blocks == 0 and vim.api.nvim_buf_line_count(bufnr) > math.max(#head, 1) then
    return nil, #head + 1
  end
  local shown = get(0, #head)
  for i, line in ipairs(head) do
    if shown[i] ~= line then
      return nil, i
    end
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

-- The part that holds the 1-based `line`, its rows from `layout`, and whether the line is in its
-- body; nil on a heading line.
function M.block_at(bufnr, ns, view, line)
  local row = line - 1
  local rows = M.layout(bufnr, ns, view)
  for index, block in ipairs(view.blocks) do
    local at = rows[index]
    if row >= at.title and row < at.finish then
      return block, at, row < at.stop
    end
  end
end

-- Save each page of `writes` through the page's buffer, so `lsg lsp` and format-on-save see the
-- save as they would in the page. A write is `{ path, name, edits }`, each edit
-- `{ first, last, shown, body }`: the lines from `first` up to `last`, counted from 0 (`last` -1
-- for the end of the file), which the view drew as `shown` and now become `body`.
--
-- Nothing is saved when a page changed after the view drew it: its buffer no longer holds `shown`
-- there, or a buffer with no unsaved edits no longer matches its file. An edit of part of a page
-- also leaves alone a page whose buffer holds unsaved edits, which the save would write too.
--
-- Returns nil once every page is saved, with each write's `lines` set to its file's lines after
-- the save; `{ changed = names }` when pages changed after the view drew them; `{ unsaved = names }`
-- when pages hold unsaved edits; `{ overlap = name }` when two edits of a page share a line; or
-- `{ failed = name, err = message }` when a page could not be saved, after the pages before it.
---@param writes table[]
function M.save(writes)
  for _, write in ipairs(writes) do
    local edits = vim.list_extend({}, write.edits)
    table.sort(edits, function(a, b)
      return a.first < b.first
    end)
    for i = 2, #edits do
      if edits[i - 1].last == -1 or edits[i].first < edits[i - 1].last then
        return { overlap = write.name }
      end
    end
  end
  local changed, unsaved = {}, {}
  for _, write in ipairs(writes) do
    write.existed = vim.fn.bufexists(write.path) == 1
    write.file = vim.fn.bufadd(write.path)
    write.loaded = vim.api.nvim_buf_is_loaded(write.file)
    if not write.loaded then
      vim.fn.bufload(write.file)
    end
    local lines = vim.api.nvim_buf_get_lines(write.file, 0, -1, false)
    local same = true
    for _, edit in ipairs(write.edits) do
      local now = vim.api.nvim_buf_get_lines(write.file, edit.first, edit.last, false)
      same = same and vim.deep_equal(now, edit.shown)
    end
    -- A buffer with no unsaved change must also match its file, which another program may have
    -- changed since Neovim read it.
    local on_disk = vim.uv.fs_stat(write.path) and vim.fn.readfile(write.path) or { "" }
    local part = false
    for _, edit in ipairs(write.edits) do
      part = part or edit.last ~= -1
    end
    if not same or (not vim.bo[write.file].modified and not vim.deep_equal(on_disk, lines)) then
      table.insert(changed, write.name)
    elseif part and vim.bo[write.file].modified then
      table.insert(unsaved, write.name)
    end
  end
  -- Close each buffer the view loaded only to save, as it was before.
  local function close(write)
    if not write.loaded and #vim.fn.win_findbuf(write.file) == 0 then
      pcall(vim.api.nvim_buf_delete, write.file, { unload = write.existed })
    end
  end
  if #changed > 0 or #unsaved > 0 then
    for _, write in ipairs(writes) do
      close(write)
    end
    return #changed > 0 and { changed = changed } or { unsaved = unsaved }
  end
  for _, write in ipairs(writes) do
    local before = vim.api.nvim_buf_get_lines(write.file, 0, -1, false)
    local modified = vim.bo[write.file].modified
    -- From the end of the page up, so each edit's lines are where the view drew them.
    local edits = vim.list_extend({}, write.edits)
    table.sort(edits, function(a, b)
      return a.first > b.first
    end)
    for _, edit in ipairs(edits) do
      vim.api.nvim_buf_set_lines(write.file, edit.first, edit.last, false, edit.body)
    end
    local ok, err = pcall(vim.api.nvim_buf_call, write.file, function()
      vim.cmd("silent keepalt write ++p")
    end)
    if not ok then
      -- Put the page's buffer back as it was. The pages saved before it now match the view, so the
      -- next `:w` saves the rest.
      vim.api.nvim_buf_set_lines(write.file, 0, -1, false, before)
      vim.bo[write.file].modified = write.loaded and modified or false
      close(write)
      return { failed = write.name, err = err }
    end
    -- The text as saved, after any format-on-save, so the next `:w` compares with it.
    write.lines = vim.api.nvim_buf_get_lines(write.file, 0, -1, false)
    close(write)
  end
  -- Tell lsg lsp about each saved page at once, so the view's next question finds the new text. A
  -- server that every Neovim on the graph shares watches the files itself, and on macOS it looks
  -- only every two seconds.
  local changes = {}
  for _, write in ipairs(writes) do
    table.insert(changes, { uri = vim.uri_from_fname(write.path), type = vim.lsp.protocol.FileChangeType.Changed })
  end
  for _, client in ipairs(vim.lsp.get_clients({ name = require("lsg.server").name })) do
    client:notify("workspace/didChangeWatchedFiles", { changes = changes })
  end
end

-- Keep each window's cursor on its line while `f` draws the view again.
function M.keep_cursors(bufnr, f)
  local cursors = {}
  for _, win in ipairs(vim.fn.win_findbuf(bufnr)) do
    cursors[win] = vim.api.nvim_win_get_cursor(win)
  end
  f()
  local count = vim.api.nvim_buf_line_count(bufnr)
  for win, cursor in pairs(cursors) do
    pcall(vim.api.nvim_win_set_cursor, win, { math.min(cursor[1], count), cursor[2] })
  end
end

-- Open `uri`'s file in the current window at the 0-based `line`, and at the server's `character`
-- on it when given, counted in the client's position encoding.
function M.open(uri, line, character, client)
  vim.cmd.edit(vim.fn.fnameescape(vim.uri_to_fname(uri)))
  local target = vim.api.nvim_get_current_buf()
  line = math.min(line + 1, vim.api.nvim_buf_line_count(target))
  local col = 0
  if character then
    -- The server counts the column in the position encoding it agreed on, and Neovim in bytes.
    local text = vim.api.nvim_buf_get_lines(target, line - 1, line, false)[1] or ""
    local encoding = client and client.offset_encoding or "utf-16"
    col = math.min(vim.str_byteindex(text, encoding, character, false), #text)
  end
  vim.api.nvim_win_set_cursor(0, { line, col })
end

-- The buffers that are views.
local buffers = {}

-- Draw snacks.nvim's indent guides in a view, as LazyVim draws them in a page. Logseq 0.10.15
-- draws a journal in its Journals view, and a query's results, with the same component as a page,
-- the children's left border included (https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L24).
-- snacks.nvim draws guides only in a buffer whose `buftype` is empty, and a view's is `acwrite`,
-- so the view asks snacks.nvim to draw each of its windows while the guides are on. The highlight
-- of the scope under the cursor stays off: snacks.nvim tracks scopes only where `buftype` is empty.
local guides = vim.api.nvim_create_namespace("lsg_journals_guides")
vim.api.nvim_set_decoration_provider(guides, {
  on_win = function(_, win, buf, top, bottom)
    if not buffers[buf] then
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

-- Make `bufnr` a view named `name`: `:w` runs the view's own write, which saves each page to its
-- file and formats it there, so the view itself is never formatted, and it keeps no swap file.
function M.setup_buffer(bufnr, name)
  vim.bo[bufnr].buftype = "acwrite"
  vim.bo[bufnr].bufhidden = "hide"
  vim.bo[bufnr].swapfile = false
  vim.api.nvim_buf_set_name(bufnr, name)
  vim.bo[bufnr].filetype = "markdown"
  vim.b[bufnr].autoformat = false
  buffers[bufnr] = true
  vim.api.nvim_create_autocmd("BufWipeout", {
    buffer = bufnr,
    once = true,
    callback = function()
      buffers[bufnr] = nil
    end,
  })
end

return M
