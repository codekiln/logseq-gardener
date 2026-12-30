-- `:Lsg query edit`: the blocks a query matches in a buffer of their own, where you edit them as
-- Logseq 0.10.15 lets you edit a query's results in place, and `:w` saves each block you changed
-- to its own page. Logseq draws the results with the block component of a page, so a click on a
-- result edits the block there
-- (https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L83-L96).
-- The view is built on `lsg.blocks_view`, which says how it shows and saves the blocks.
local blocks_view = require("lsg.blocks_view")
local server = require("lsg.server")

local M = {}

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

local spec = {
  words = { head = "the query's title", part = "result", parts = "results" },
  head = function(view)
    local count = #view.results
    return { ("# %s · %d result%s"):format(view.title, count, count == 1 and "" or "s"), "" }
  end,
  -- The view finds its query by the query's line, which may have moved, and keeps what it shows
  -- when the query is gone.
  fetch = function(view, done, quiet)
    local line = query_line(view)
    if not line then
      return done(nil)
    end
    view.line = line
    request(vim.lsp.get_client_by_id(view.client_id), view.uri, view.line, done, quiet)
  end,
}

-- Save each result whose lines changed to its page.
---@param bufnr integer
function M.write(bufnr)
  blocks_view.write(bufnr)
end

-- Open the page of the line under the cursor at that line.
M.follow = blocks_view.follow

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
    -- The name is the view's URI for `lsg lsp`, so the page's path keeps its percent-encoding, as
    -- a space in a URI must.
    local name = ("lsg://query%s:%d"):format((uri:gsub("^file://", "")), line + 1)
    local bufnr = blocks_view.create(client, name, spec, { uri = uri, line = line, text = text, title = "" })
    blocks_view.show(bufnr, result)
    -- `:buffer` sets the alternate file and the jump list, so `Ctrl-^` and `Ctrl-o` come back.
    if vim.api.nvim_win_is_valid(win) then
      vim.api.nvim_win_call(win, function()
        vim.cmd.buffer(bufnr)
      end)
    end
  end)
end

return M
