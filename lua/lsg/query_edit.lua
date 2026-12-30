-- `:Lsg query edit`: the blocks a query matches in a buffer of their own, where you edit them as
-- Logseq 0.10.15 lets you edit a query's results in place, and `:w` saves each block you changed
-- to its own page. Logseq draws the results with the block component of a page, so a click on a
-- result edits the block there
-- (https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L83-L96).
--
-- Each result shows under a title line with its page and the blocks above it, then its lines and
-- its children's, as its page holds them, less the result's own indentation. The view is built on
-- `lsg.pages_view`, as the Journals view is: `:w` saves nothing when a title changed, a page
-- changed after the view showed it, or a page holds unsaved edits. `<CR>` opens the page at the
-- line under the cursor.
local pages_view = require("lsg.pages_view")
local server = require("lsg.server")

local M = {}

local ns = vim.api.nvim_create_namespace("lsg_query_edit")

-- Each view by its buffer: the client it asks, the query's page and line, the query's title and
-- the results it drew.
---@type table<integer, { client_id: integer, uri: string, line: integer, text: string, title: string, results: table[], head?: string[], blocks: table[] }>
local views = {}

-- The leading white space every line of `lines` that has text starts with, taken from the first.
local function common_indent(lines)
  local indent = (lines[1] or ""):match("^%s*")
  for _, line in ipairs(lines) do
    if line:match("%S") and line:sub(1, #indent) ~= indent then
      return ""
    end
  end
  return indent
end

-- What the view draws for one result.
local function render(result, last)
  local indent = common_indent(result.lines)
  local body = {}
  for _, line in ipairs(result.lines) do
    -- A line with no text shows as the page holds it, so saving puts it back unchanged.
    table.insert(body, line:match("%S") and line:sub(#indent + 1) or line)
  end
  local title = table.concat(vim.list_extend({ result.page }, result.breadcrumb or {}), " › ")
  return {
    result = result,
    indent = indent,
    title = "## " .. title,
    body = body,
    -- The lines the page held when the view drew them, so `:w` can tell they are still there.
    shown = result.lines,
    tail = last and {} or { "" },
  }
end

local function draw(bufnr)
  local view = views[bufnr]
  local count = #view.results
  view.head = { ("# %s · %d result%s"):format(view.title, count, count == 1 and "" or "s"), "" }
  view.blocks = {}
  for index, result in ipairs(view.results) do
    table.insert(view.blocks, render(result, index == count))
  end
  pages_view.keep_cursors(bufnr, function()
    pages_view.draw(bufnr, ns, view)
  end)
end

-- Ask `lsg lsp` for the results of the query on the 0-based `line` of `uri`, and pass the answer,
-- or nil after a warning, to `done`. `quiet` leaves out the warning.
local function request(client, uri, line, done, quiet)
  client:request("workspace/executeCommand", {
    command = "lsg.queryResults",
    arguments = { { textDocument = { uri = uri }, position = { line = line, character = 0 } } },
  }, function(err, result)
    if err or type(result) ~= "table" then
      if not quiet then
        vim.notify(err and err.message or "lsg lsp sent no results", vim.log.levels.WARN)
      end
      return done(nil)
    end
    if result.refusal then
      if quiet then
        return done(nil)
      end
      vim.notify(("Lsg query edit: %s."):format(result.refusal), vim.log.levels.WARN)
      return done(nil)
    end
    done(result)
  end)
end

-- The 0-based line of the query's page that holds the query's text now, the line it was on
-- first, or nil when no line holds it.
local function query_line(view)
  local path = vim.uri_to_fname(view.uri)
  local source = vim.fn.bufnr(path)
  local lines = source ~= -1 and vim.api.nvim_buf_is_loaded(source) and vim.api.nvim_buf_get_lines(source, 0, -1, false)
    or (vim.uv.fs_stat(path) and vim.fn.readfile(path) or {})
  if lines[view.line + 1] == view.text then
    return view.line
  end
  local best
  for i, line in ipairs(lines) do
    if line == view.text and (not best or math.abs(i - 1 - view.line) < math.abs(best - view.line)) then
      best = i - 1
    end
  end
  return best
end

-- Show the query's results again, unless the view holds edits you have not saved. The view finds
-- its query by the query's line, which may have moved, and keeps what it shows when the query is
-- gone.
local function refresh(bufnr)
  local view = views[bufnr]
  local client = view and vim.lsp.get_client_by_id(view.client_id)
  if not client or vim.bo[bufnr].modified then
    return
  end
  local line = query_line(view)
  if not line then
    return
  end
  view.line = line
  request(client, view.uri, view.line, function(result)
    if not result or views[bufnr] ~= view or not vim.api.nvim_buf_is_valid(bufnr) or vim.bo[bufnr].modified then
      return
    end
    view.title, view.results = result.title, result.blocks
    draw(bufnr)
  end, true)
end

-- Save each result whose lines changed to its page, all of one page's results in one save.
---@param bufnr integer
function M.write(bufnr)
  local view = views[bufnr]
  if not view then
    return
  end
  local bodies, row = pages_view.read(bufnr, ns, view)
  if not bodies then
    vim.notify(
      ("Line %d is the query's title, a result's title or the line between two results, and it changed. Move your text into a result's lines, or undo the change, and save again. Nothing was saved."):format(
        row
      ),
      vim.log.levels.WARN
    )
    return
  end
  local writes, by_path = {}, {}
  for index, block in ipairs(view.blocks) do
    if not vim.deep_equal(bodies[index], block.body) then
      local body = {}
      for _, line in ipairs(bodies[index]) do
        -- A line with no text keeps what you typed, as the view showed it.
        table.insert(body, line:match("%S") and block.indent .. line or line)
      end
      local path = vim.uri_to_fname(block.result.uri)
      local write = by_path[path]
      if not write then
        write = { path = path, name = block.result.page, edits = {} }
        by_path[path] = write
        table.insert(writes, write)
      end
      local first = block.result.start
      table.insert(
        write.edits,
        { first = first, last = first + #block.shown, shown = block.shown, body = body, index = index }
      )
    end
  end
  if #writes == 0 then
    vim.bo[bufnr].modified = false
    return
  end
  local problem = pages_view.save(writes)
  -- Keep what each saved page now holds, so the next `:w` compares with it: each saved result
  -- holds its lines as saved, after any format-on-save, and the results below it in its page move
  -- with them.
  for _, write in ipairs(writes) do
    if write.lines then
      local edits = vim.list_extend({}, write.edits)
      table.sort(edits, function(a, b)
        return a.first < b.first
      end)
      for _, block in ipairs(view.blocks) do
        local result = block.result
        if vim.uri_to_fname(result.uri) == write.path then
          local shift = 0
          for _, edit in ipairs(edits) do
            if edit.first < result.start then
              shift = shift + #edit.body - #edit.shown
            elseif edit.first == result.start then
              local start = result.start + shift
              result.lines = vim.list_slice(write.lines, start + 1, start + #edit.body)
              block.shown = result.lines
              block.body = bodies[edit.index]
            end
          end
          result.start = result.start + shift
        end
      end
    end
  end
  if problem and problem.changed then
    vim.notify(
      ("%s changed after this view showed it. Open it with <CR> to merge your edit, or undo it here and open the view again to see the new text. Nothing was saved."):format(
        table.concat(problem.changed, ", ")
      ),
      vim.log.levels.WARN
    )
    return
  end
  if problem and problem.unsaved then
    vim.notify(
      ("%s has unsaved edits, which saving here would write too. Save or undo them in that page, then save here again. Nothing was saved."):format(
        table.concat(problem.unsaved, ", ")
      ),
      vim.log.levels.WARN
    )
    return
  end
  if problem and problem.overlap then
    vim.notify(
      ("Two results of %s share lines. Edit one of them, and save again. Nothing was saved."):format(problem.overlap),
      vim.log.levels.WARN
    )
    return
  end
  if problem then
    vim.notify(
      ("Could not save %s: %s. The pages before it were saved; your edit is still in the view."):format(
        problem.failed,
        problem.err
      ),
      vim.log.levels.ERROR
    )
    return
  end
  draw(bufnr)
  -- Ask again: a saved block may now match the query or not.
  vim.defer_fn(function()
    if views[bufnr] == view and vim.api.nvim_buf_is_valid(bufnr) then
      refresh(bufnr)
    end
  end, 300)
end

-- The page and 0-based line that the 1-based `line` of the view opens, or nil on the query's title.
local function place_at(bufnr, line)
  local block, at, in_body = pages_view.block_at(bufnr, ns, views[bufnr], line)
  if not block then
    return
  end
  local offset = in_body and math.max(line - 1 - at.title - 1, 0) or 0
  return block.result.uri, block.result.start + math.min(offset, math.max(#block.shown - 1, 0))
end

-- Open the page of the line under the cursor at that line.
function M.follow()
  local bufnr = vim.api.nvim_get_current_buf()
  local view = views[bufnr]
  if not view then
    return
  end
  local uri, line = place_at(bufnr, vim.api.nvim_win_get_cursor(0)[1])
  if uri then
    pages_view.open(uri, line, nil, vim.lsp.get_client_by_id(view.client_id))
  end
end

local function create(client, uri, line, text)
  -- The name is the view's URI for `lsg lsp`, so the page's path keeps its percent-encoding, as a
  -- space in a URI must.
  local name = ("lsg://query%s:%d"):format((uri:gsub("^file://", "")), line + 1)
  local existing = vim.fn.bufnr(name)
  if existing ~= -1 and views[existing] then
    return existing
  end
  local bufnr = vim.api.nvim_create_buf(true, true)
  pages_view.setup_buffer(bufnr, name)
  views[bufnr] = { client_id = client.id, uri = uri, line = line, text = text, title = "", results = {}, blocks = {} }
  require("lsg.keymap").set("n", "<CR>", M.follow, { buffer = bufnr, desc = "Open this line's page", silent = true })
  local group = vim.api.nvim_create_augroup("lsg_query_edit_" .. bufnr, { clear = true })
  vim.api.nvim_create_autocmd("BufWriteCmd", {
    group = group,
    buffer = bufnr,
    callback = function()
      M.write(bufnr)
    end,
  })
  -- Coming back from a page you edited shows its new text.
  vim.api.nvim_create_autocmd("BufEnter", {
    group = group,
    buffer = bufnr,
    callback = function()
      refresh(bufnr)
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
  -- Completion, hover, go to definition and find references work in the view, as in a page.
  vim.lsp.buf_attach_client(bufnr, client.id)
  return bufnr
end

-- Open the results of the query on the cursor's block in the current window.
function M.open()
  local source = vim.api.nvim_get_current_buf()
  local client = server.client(source)
  if not client then
    vim.notify("lsg lsp is not attached to this buffer. Open a page of a Logseq graph.", vim.log.levels.WARN)
    return
  end
  if not server.offers(client, "lsg.queryResults") then
    vim.notify("The running lsg lacks lsg.queryResults. Update lsg to use this command.", vim.log.levels.WARN)
    return
  end
  local row = vim.api.nvim_win_get_cursor(0)[1] - 1
  -- The query's own line, so the view finds the query again however the cursor moves.
  local query = require("lsg.query").around(source, row)
  local line = query and query.position.line or row
  local uri = vim.uri_from_bufnr(source)
  local win = vim.api.nvim_get_current_win()
  request(client, uri, line, function(result)
    if not result then
      return
    end
    if #result.blocks == 0 then
      vim.notify("Lsg query edit: the query matches no blocks.", vim.log.levels.INFO)
      return
    end
    local text = vim.api.nvim_buf_is_valid(source) and vim.api.nvim_buf_get_lines(source, line, line + 1, false)[1] or ""
    local bufnr = create(client, uri, line, text)
    local view = views[bufnr]
    if not vim.bo[bufnr].modified then
      view.title, view.results = result.title, result.blocks
      draw(bufnr)
    end
    -- `:buffer` sets the alternate file and the jump list, so `Ctrl-^` and `Ctrl-o` come back.
    if vim.api.nvim_win_is_valid(win) then
      vim.api.nvim_win_call(win, function()
        vim.cmd.buffer(bufnr)
      end)
    end
  end)
end

return M
