-- Show what each query matches under the query, as Logseq 0.10.15 draws `{{query …}}` and
-- `#+BEGIN_QUERY` in place: a title with the count of results, then the matching blocks under the
-- title of their page, or the matching pages. `lsg lsp` lays out the lines with its `lsg/queries`
-- request; the plugin draws them as virtual lines, which the cursor skips and nothing writes to the
-- file. `<CR>` on the query's line picks a result and opens its page at the result's line.
--
-- A query Logseq shows as a table, such as one whose block has `query-table:: true`, gets the
-- table's lines, its columns lined up by `lsg lsp`. The keys under `<localleader>q` switch a query
-- between a list and a table, sort its table and choose its columns; `lsg lsp` writes the
-- properties Logseq writes for each with its `lsg.queryTable` command.
local M = {}

M.ns = vim.api.nvim_create_namespace("lsg.query")

-- The module's own autocommands, so clearing them for a buffer leaves other modules' alone.
local group = vim.api.nvim_create_augroup("lsg.query", { clear = true })

-- What `lsg/queries` last answered for each buffer, so turning the switch on draws at once.
local answers = {}
-- A timer for each buffer, so a burst of changes sends one request.
local timers = {}
-- The buffers changed in Insert mode, whose queries run again when Insert mode ends.
local pending = {}

-- Logseq draws the results in its own text colours inside the query's box; here the frame and the
-- titles share the embeds' colours, so a query reads as a box of other pages' text, as an embed does.
-- `default` lets a colour scheme override them.
local function set_highlight_groups()
  vim.api.nvim_set_hl(0, "LsgQueryFrame", { link = "LsgEmbedFrame", default = true })
  vim.api.nvim_set_hl(0, "LsgQuery", { link = "LsgEmbed", default = true })
  vim.api.nvim_set_hl(0, "LsgQueryTitle", { link = "Title", default = true })
  vim.api.nvim_set_hl(0, "LsgQueryPage", { link = "LsgEmbedTitle", default = true })
  vim.api.nvim_set_hl(0, "LsgQueryBreadcrumb", { link = "Comment", default = true })
end

-- The highlight group of each kind of line, which `lsg.embed` also uses for a query in an embed.
local groups = {
  title = "LsgQueryTitle",
  page = "LsgQueryPage",
  breadcrumb = "LsgQueryBreadcrumb",
  text = "LsgQuery",
  empty = "LsgQueryFrame",
  failed = "DiagnosticWarn",
  more = "LsgQueryFrame",
  header = "LsgQueryTitle",
  rule = "LsgQueryFrame",
  row = "LsgQuery",
}

M.groups = groups

-- Scroll each window whose cursor is on the query's last line just enough to show the lines under
-- it, as `lsg.embed` does for an embed.
local function reveal(buf, row, count)
  for _, win in ipairs(vim.fn.win_findbuf(buf)) do
    if vim.api.nvim_win_get_cursor(win)[1] - 1 == row then
      local top = vim.fn.line("w0", win)
      local used = vim.api.nvim_win_text_height(win, { start_row = top - 1, end_row = row }).all
      local over = math.min(used + count - vim.api.nvim_win_get_height(win), row + 1 - top)
      if over > 0 then
        vim.api.nvim_win_call(win, function()
          vim.cmd("normal! " .. over .. vim.keycode("<C-e>"))
        end)
      end
    end
  end
end

-- Draw the buffer's queries from the last answer, under the last line of each query and lined up
-- with the text of the block that writes it.
---@param buf integer
function M.draw(buf)
  if not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  vim.api.nvim_buf_clear_namespace(buf, M.ns, 0, -1)
  if not require("lsg").config.queries then
    return
  end
  local count = vim.api.nvim_buf_line_count(buf)
  for _, query in ipairs(answers[buf] or {}) do
    local row = query["end"].line
    if row < count and #query.lines > 0 then
      local first = vim.api.nvim_buf_get_lines(buf, query.position.line, query.position.line + 1, false)[1] or ""
      local pad = string.rep(" ", vim.fn.strdisplaywidth(first:match("^%s*%-? ?") or ""))
      local virt_lines = {}
      for _, item in ipairs(query.lines) do
        virt_lines[#virt_lines + 1] = {
          { pad .. item.prefix, "LsgQueryFrame" },
          { item.text, groups[item.kind] or "LsgQuery" },
        }
      end
      vim.api.nvim_buf_set_extmark(buf, M.ns, row, 0, { virt_lines = virt_lines })
      reveal(buf, row, #virt_lines)
    end
  end
end

-- Ask `lsg lsp` for the buffer's queries and draw them.
---@param buf integer
function M.fetch(buf)
  local client = require("lsg.server").client(buf)
  if not client or not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  local tick = vim.b[buf].changedtick
  client:request("lsg/queries", { textDocument = { uri = vim.uri_from_bufnr(buf) } }, function(err, result)
    -- An answer to a request sent before a later change would draw the results at old lines.
    if err or not vim.api.nvim_buf_is_valid(buf) or vim.b[buf].changedtick ~= tick then
      return
    end
    answers[buf] = result or {}
    M.draw(buf)
  end, buf)
end

-- Fetch the queries of a buffer a moment after the last change.
local function later(buf, delay)
  local timer = timers[buf]
  if not timer then
    timer = assert(vim.uv.new_timer())
    timers[buf] = timer
  end
  timer:start(delay, 0, vim.schedule_wrap(function()
    M.fetch(buf)
  end))
end

-- Whether Neovim is in Insert or Replace mode, where you're typing.
local function typing()
  local mode = vim.api.nvim_get_mode().mode:sub(1, 1)
  return mode == "i" or mode == "R"
end

-- Run a buffer's queries again a moment from now, or, while you type, once you stop: running a
-- query reads the whole graph, and a keystroke's completion must not wait behind it.
local function soon(buf, delay)
  if typing() then
    pending[buf] = true
  else
    later(buf, delay)
  end
end

-- A change in any page can change what a query matches, so after a change, run again the queries of
-- each other buffer that shows results in a window.
---@param client_id integer
---@param changed integer|nil the buffer that changed, which fetches its own queries
function M.refresh(client_id, changed)
  local client = vim.lsp.get_client_by_id(client_id)
  for buf in pairs(client and client.attached_buffers or {}) do
    if buf ~= changed and answers[buf] and #answers[buf] > 0 and #vim.fn.win_findbuf(buf) > 0 then
      soon(buf, 300)
    end
  end
end

---@param client vim.lsp.Client
---@param buf integer
function M.attach(client, buf)
  vim.api.nvim_clear_autocmds({ group = group, buffer = buf })
  vim.api.nvim_create_autocmd("LspNotify", {
    group = group,
    buffer = buf,
    callback = function(args)
      local method = args.data.method
      if args.data.client_id == client.id and (method == "textDocument/didChange" or method == "textDocument/didSave") then
        soon(buf, 150)
        M.refresh(client.id, buf)
      end
    end,
  })
  -- Coming back to a page shows what its queries match now.
  vim.api.nvim_create_autocmd("BufEnter", {
    group = group,
    buffer = buf,
    callback = function()
      if answers[buf] and #answers[buf] > 0 then
        M.fetch(buf)
      end
    end,
  })
  -- When the buffer goes, or the server stops, drop its results.
  vim.api.nvim_create_autocmd({ "BufWipeout", "LspDetach" }, {
    group = group,
    buffer = buf,
    callback = function(args)
      if args.event == "LspDetach" and args.data.client_id ~= client.id then
        return
      end
      answers[buf] = nil
      pending[buf] = nil
      if timers[buf] then
        timers[buf]:close()
        timers[buf] = nil
      end
      if vim.api.nvim_buf_is_valid(buf) then
        vim.api.nvim_buf_clear_namespace(buf, M.ns, 0, -1)
      end
      vim.api.nvim_clear_autocmds({ group = group, buffer = buf })
    end,
  })
  M.fetch(buf)
end

-- The query that starts on line `row`, counted from 0, as the last answer gives it: the line of a
-- `{{query}}`, or of `#+BEGIN_QUERY`.
---@param buf integer
---@param row integer
function M.at(buf, row)
  for _, query in ipairs(answers[buf] or {}) do
    if query.position.line == row then
      return query
    end
  end
end

-- Open the file of a result at its line.
local function open(item)
  vim.cmd.edit(vim.fn.fnameescape(vim.uri_to_fname(item.uri)))
  local last = vim.api.nvim_buf_line_count(0)
  vim.api.nvim_win_set_cursor(0, { math.min(item.line + 1, last), 0 })
  vim.cmd("normal! ^zv")
end

-- On a query's first line, pick one of its results and open its page at the result's line.
-- Elsewhere, or on a query with no results, what `<CR>` does in Vim: go to the first character of
-- the next line.
function M.follow()
  local buf = vim.api.nvim_get_current_buf()
  local row = vim.api.nvim_win_get_cursor(0)[1] - 1
  local query = M.at(buf, row)
  local function vim_enter()
    vim.cmd("normal! " .. vim.v.count1 .. vim.keycode("<CR>"))
  end
  if not query or not require("lsg").config.queries then
    return vim_enter()
  end
  -- The lines stop after the first results of a long query, so `gr`, which lists every result,
  -- picks among them all. It needs the cursor inside the query.
  if query.lines[#query.lines].kind == "more" then
    local line = vim.api.nvim_buf_get_lines(buf, row, row + 1, false)[1]
    local col = line:lower():find("{{query", 1, true) or line:upper():find("#+BEGIN_QUERY", 1, true)
    vim.api.nvim_win_set_cursor(0, { row + 1, (col or 1) + 1 })
    return vim.lsp.buf.references()
  end
  -- A result's lines name its page, so each row in the picker starts with the page's title.
  local items, page = {}, nil
  for _, item in ipairs(query.lines) do
    if item.kind == "page" then
      page = item.text
    end
    -- A result's first line, a page a query for pages matches, or a row of a table; not a
    -- breadcrumb, a page's title above its blocks or a child of a result.
    if item.uri and item.kind == "row" then
      items[#items + 1] = { uri = item.uri, line = item.line, label = item.text }
    elseif item.uri and item.prefix == "┃ • " and (item.kind == "text" or item.kind == "page") then
      local label = item.kind == "page" and item.text or ((page and page .. " › " or "") .. item.text)
      items[#items + 1] = { uri = item.uri, line = item.line, label = label }
    end
  end
  if #items == 0 then
    return vim_enter()
  end
  vim.ui.select(items, {
    prompt = "Open a result",
    format_item = function(item)
      return item.label
    end,
  }, function(item)
    if item then
      open(item)
    end
  end)
end

-- The query whose block holds line `row`, counted from 0, as the last answer gives it: from the
-- block's first line to the query's last.
---@param buf integer
---@param row integer
function M.around(buf, row)
  for _, query in ipairs(answers[buf] or {}) do
    local block = query.block or { start = query.position.line, ["end"] = query["end"].line }
    if row >= math.min(block.start, query.position.line) and row <= math.max(block["end"], query["end"].line) then
      return query
    end
  end
end

-- The query at the cursor and the client that changes it, or nil after a warning.
local function query_here()
  local buf = vim.api.nvim_get_current_buf()
  local client = require("lsg.server").client(buf)
  if not client then
    vim.notify("lsg lsp is not attached to this buffer. Open a page of a Logseq graph.", vim.log.levels.WARN)
    return
  end
  if not require("lsg.server").offers(client, "lsg.queryTable") then
    vim.notify("The running lsg lacks lsg.queryTable. Update lsg to use this command.", vim.log.levels.WARN)
    return
  end
  local query = M.around(buf, vim.api.nvim_win_get_cursor(0)[1] - 1)
  if not query then
    vim.notify("Put the cursor on a block with a {{query}} or #+BEGIN_QUERY.", vim.log.levels.WARN)
    return
  end
  return buf, client, query
end

-- Ask `lsg lsp` to change the table of the query at the cursor. The server shows why it can't.
local function change(buf, client, argument)
  local params = vim.lsp.util.make_position_params(0, client.offset_encoding)
  argument.textDocument = params.textDocument
  argument.position = params.position
  client:request("workspace/executeCommand", { command = "lsg.queryTable", arguments = { argument } }, function() end, buf)
end

-- Switch the query at the cursor between a list and a table, as the switch beside a query's count
-- does in Logseq. Writes `query-table::`.
function M.switch_table()
  local buf, client, query = query_here()
  if not buf then
    return
  end
  if not query.switch then
    vim.notify("This query always shows as a table or always as a list.", vim.log.levels.WARN)
    return
  end
  change(buf, client, { change = "switch" })
end

-- Sort the table of the query at the cursor by `column`, or by a column you pick, as a click on a
-- column's title does in Logseq: a second time sorts the other way. Writes `query-sort-by::` and
-- `query-sort-desc::`.
---@param column? string
function M.sort(column)
  local buf, client, query = query_here()
  if not buf then
    return
  end
  if column then
    return change(buf, client, { change = "sort", column = column })
  end
  if not query.table or #query.columns == 0 then
    vim.notify("This query shows a list. Switch it to a table first.", vim.log.levels.WARN)
    return
  end
  vim.ui.select(query.columns, {
    prompt = "Sort by",
    format_item = function(item)
      if item == query.sortBy then
        return item .. (query.descending and "  ↓ (choose again for ↑)" or "  ↑ (choose again for ↓)")
      end
      return item
    end,
  }, function(item)
    if item then
      change(buf, client, { change = "sort", column = item })
    end
  end)
end

-- Show or hide `column` in the table of the query at the cursor, or pick one to show or hide, as
-- Logseq's settings dialog for a query does. Writes `query-properties::`.
---@param column? string
function M.properties(column)
  local buf, client, query = query_here()
  if not buf then
    return
  end
  local shown = {}
  for _, name in ipairs(query.columns) do
    shown[name] = true
  end
  if column then
    -- `lsg lsp` reads a column's name as Logseq does, in lower case and without a leading `:`.
    column = column:gsub("^:", ""):lower()
    return change(buf, client, { change = "column", column = column, shown = not shown[column] })
  end
  vim.ui.select(query.keys, {
    prompt = "Show or hide a column",
    format_item = function(item)
      return (shown[item] and "[x] " or "[ ] ") .. item
    end,
  }, function(item)
    if item then
      change(buf, client, { change = "column", column = item, shown = not shown[item] })
    end
  end)
end

-- The columns of the query at the cursor, for completing `:Lsg query sort` and `properties`.
---@param all boolean every column the results offer, not only the ones shown
function M.column_names(all)
  local query = M.around(vim.api.nvim_get_current_buf(), vim.api.nvim_win_get_cursor(0)[1] - 1)
  return query and (all and query.keys or query.columns) or {}
end

-- Show or hide the results in every buffer, those of a query in an embed included.
---@param on boolean
function M.set(on)
  require("lsg").config.queries = on
  for buf in pairs(answers) do
    M.draw(buf)
  end
  require("lsg.embed").queries_switched()
end

function M.setup()
  set_highlight_groups()
  -- Run the queries put off while you typed, once you leave Insert or Replace mode by any key,
  -- `Ctrl-c` included, which skips `InsertLeave`.
  vim.api.nvim_clear_autocmds({ group = group, event = "ModeChanged" })
  vim.api.nvim_create_autocmd("ModeChanged", {
    group = group,
    callback = function()
      if typing() then
        return
      end
      for buf in pairs(pending) do
        pending[buf] = nil
        if vim.api.nvim_buf_is_valid(buf) then
          later(buf, 150)
        end
      end
    end,
  })
  vim.api.nvim_clear_autocmds({ group = group, event = "ColorScheme" })
  vim.api.nvim_create_autocmd("ColorScheme", {
    group = group,
    callback = set_highlight_groups,
  })
end

return M
