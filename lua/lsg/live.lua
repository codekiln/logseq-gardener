-- `:Lsg live`: open the current page in the live web view that `lsg lsp` serves. The view draws
-- the page from the unsaved buffer, redraws it as you type, and sends a block you edit in the
-- browser back to the buffer. The buffer's `lsg lsp` starts the view the first time it is asked
-- and stops it when it exits. Once this Neovim has opened the view, the view follows each page
-- you enter, marks the block under the cursor and zooms as the current window zooms, and a link
-- you click or a zoom you make in the browser reaches this Neovim, unless `live_follow` in
-- `setup()` or the `lsg_live_follow` switch is off.
local M = {}

-- The ids of the clients this Neovim opened the live view through. Only these tell the view which
-- page you enter, so a Neovim that never opened the browser sends nothing.
M.opened = {}

-- The buffer's client, when this Neovim opened the view through it, following is on, and the
-- client offers `command`. Nil in a buffer with no `lsg lsp`, such as a terminal or the file
-- explorer.
local function following_client(bufnr, command)
  if next(M.opened) == nil or not require("lsg").config.live_follow or vim.bo[bufnr].buftype ~= "" then
    return
  end
  local server = require("lsg.server")
  local client = server.client(bufnr)
  if client and M.opened[client.id] and server.offers(client, command) then
    return client
  end
end

-- The first line of the block last sent for each buffer, so a move inside one block sends nothing.
local sent = {}

-- The first line of the block that holds line `lnum` of the buffer, counted from 1: the nearest
-- line at or above it that starts with `- ` or is a lone `-` after its indent. Reads only the
-- block's own lines, a chunk at a time. Line 1 when no block starts above, such as on the page's
-- properties.
local function block_start(bufnr, lnum)
  while lnum >= 1 do
    local first = math.max(1, lnum - 63)
    local lines = vim.api.nvim_buf_get_lines(bufnr, first - 1, lnum, false)
    for i = #lines, 1, -1 do
      if lines[i]:match("^%s*%- ") or lines[i]:match("^%s*%-$") then
        return first + i - 1
      end
    end
    lnum = first - 1
  end
  return 1
end

-- The first line of the zoomed block last sent for each buffer, or false for the whole page.
local sent_zoom = {}
-- True while this Neovim zooms as the browser asked, so the window it switches to, still unzoomed,
-- sends nothing.
local applying = false

-- The first line of the block the current window zooms into, or false for the whole page.
local function zoom_line()
  return require("lsg.zoom").range(vim.api.nvim_get_current_win()) or false
end

-- Tell the live view which block the current window zooms into, or that it shows the whole page,
-- so the browser zooms the same way. Sends only when that changed for the buffer, so a cursor
-- move or a window change that keeps the zoom sends nothing.
---@param bufnr? integer
function M.zoom(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  if next(M.opened) == nil or bufnr ~= vim.api.nvim_get_current_buf() then
    return
  end
  local client = not applying and following_client(bufnr, "lsg.liveZoom")
  if not client then
    return
  end
  local line = zoom_line()
  if sent_zoom[bufnr] == line then
    return
  end
  sent_zoom[bufnr] = line
  client:request("workspace/executeCommand", {
    command = "lsg.liveZoom",
    arguments = { vim.uri_from_bufnr(bufnr), line or vim.NIL },
  }, function() end, bufnr)
end

-- Tell the live view which block of the current buffer's page holds the cursor, so the browser
-- marks it and keeps it in view, and which block the window zooms into. Sends only when the
-- cursor is in another block than last time, so typing inside a block sends nothing.
---@param bufnr? integer
function M.cursor(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  if next(M.opened) == nil or bufnr ~= vim.api.nvim_get_current_buf() then
    return
  end
  M.zoom(bufnr)
  -- The client first, so a buffer with no `lsg lsp`, such as a large log file, reads no lines.
  local client = following_client(bufnr, "lsg.liveCursor")
  if not client then
    return
  end
  local line = block_start(bufnr, vim.api.nvim_win_get_cursor(0)[1])
  if sent[bufnr] == line then
    return
  end
  sent[bufnr] = line
  client:request("workspace/executeCommand", {
    command = "lsg.liveCursor",
    arguments = { vim.uri_from_bufnr(bufnr), line },
  }, function() end, bufnr)
end

-- Tell the live view that you entered the buffer's page, so the browser shows it, then which
-- block holds the cursor. Sends nothing while following is off, before this Neovim opened the
-- view, or in a buffer with no `lsg lsp`.
---@param bufnr? integer
function M.follow(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = following_client(bufnr, "lsg.liveFollow")
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.liveFollow",
    arguments = { vim.uri_from_bufnr(bufnr) },
  }, function() end, bufnr)
  sent[bufnr] = nil
  sent_zoom[bufnr] = nil
  M.cursor(bufnr)
end

-- Turn following on or off. Turning it on brings the browser to the current page and the
-- cursor's block at once.
---@param on boolean
function M.set_follow(on)
  require("lsg").config.live_follow = on
  local server = require("lsg.server")
  if on then
    -- Following comes back on even from a buffer that is no page, so a link clicked in the
    -- browser opens its page here again.
    for id in pairs(M.opened) do
      local client = vim.lsp.get_client_by_id(id)
      if client and server.offers(client, "lsg.liveFollow") then
        client:request("workspace/executeCommand", { command = "lsg.liveFollow", arguments = {} }, function() end)
      end
    end
    M.follow()
    return
  end
  -- The view forgets the cursor lines and zooms it remembered, so a page the browser opens while
  -- following is off is not marked, scrolled or zoomed. Each zoom goes again once following
  -- comes back.
  sent_zoom = {}
  for id in pairs(M.opened) do
    local client = vim.lsp.get_client_by_id(id)
    if client and server.offers(client, "lsg.liveCursor") then
      client:request("workspace/executeCommand", { command = "lsg.liveCursor", arguments = {} }, function() end)
    end
  end
end

-- Answer the live view's `lsg/undo` request: undo the last change to the buffer of
-- `params.textDocument.uri`, or redo it when `params.redo` is set, so `Mod+Z` in the browser and `u`
-- here share one history. The change reaches `lsg lsp` as the buffer's next change. Answers
-- whether the buffer changed: not when there is nothing to undo or the buffer is not loaded.
---@param params { textDocument: { uri: string }, redo: boolean? }
---@return { applied: boolean }
function M.undo(params)
  local uri = params and params.textDocument and params.textDocument.uri
  local bufnr = uri and vim.uri_to_bufnr(uri)
  if not bufnr or not vim.api.nvim_buf_is_loaded(bufnr) then
    return { applied = false }
  end
  local tick = vim.api.nvim_buf_get_changedtick(bufnr)
  vim.api.nvim_buf_call(bufnr, function()
    -- `silent!` keeps "Already at oldest change" from the message area: the browser stays quiet,
    -- as Logseq does.
    vim.cmd(params.redo and "silent! redo" or "silent! undo")
  end)
  return { applied = vim.api.nvim_buf_get_changedtick(bufnr) ~= tick }
end

-- Answer the live view's `lsg/zoom` request: the person zoomed the page of
-- `params.textDocument.uri` in the browser, into the block on `params.line`, or out to the whole
-- page when it has no line. The current window zooms when it shows the page, else the first window
-- of the tab page that shows it, else the current window after it opens the page. The zoom counts
-- as sent, so it doesn't go back to the browser.
---@param params { textDocument: { uri: string }, line: integer? }
---@return { applied: boolean }
function M.zoom_request(params)
  local uri = params and params.textDocument and params.textDocument.uri
  if not uri then
    return { applied = false }
  end
  local bufnr = vim.uri_to_bufnr(uri)
  local win = vim.api.nvim_get_current_win()
  if vim.api.nvim_win_get_buf(win) ~= bufnr then
    win = nil
    for _, other in ipairs(vim.api.nvim_tabpage_list_wins(0)) do
      if vim.api.nvim_win_get_buf(other) == bufnr then
        win = other
        break
      end
    end
  end
  applying = true
  local ok, err = pcall(function()
    if not win then
      -- A window with `winfixbuf` refuses the page, and the zoom stays in the browser.
      win = vim.api.nvim_get_current_win()
      vim.fn.bufload(bufnr)
      vim.bo[bufnr].buflisted = true
      vim.api.nvim_win_set_buf(win, bufnr)
    end
    local line = params.line ~= vim.NIL and params.line or nil
    require("lsg.zoom").zoom_to(win, line)
  end)
  applying = false
  if not ok then
    return { applied = false, message = tostring(err) }
  end
  if win == vim.api.nvim_get_current_win() then
    sent_zoom[bufnr] = zoom_line()
  end
  return { applied = true }
end

-- Open the buffer's page in the live view.
---@param bufnr? integer
function M.open(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local server = require("lsg.server")
  local client = server.client(bufnr)
  if not client then
    vim.notify(
      "Lsg live: the live view needs lsg lsp attached to this buffer. Open a page of a Logseq graph.",
      vim.log.levels.WARN
    )
    return
  end
  if not server.offers(client, "lsg.liveView") then
    vim.notify("The running lsg lacks lsg.liveView. Update lsg to use this command.", vim.log.levels.WARN)
    return
  end
  -- With following off, a link clicked in the browser moves only the browser.
  client:request("workspace/executeCommand", {
    command = "lsg.liveView",
    arguments = { vim.uri_from_bufnr(bufnr), { follow = require("lsg").config.live_follow and true or false } },
  }, function(err, result)
    if err or type(result) ~= "table" or type(result.url) ~= "string" then
      vim.notify("Lsg live: " .. (err and err.message or "lsg lsp answered no address"), vim.log.levels.WARN)
      return
    end
    -- The server now follows this Neovim, the one that opened the view last.
    M.opened[client.id] = true
    vim.schedule(function()
      sent[bufnr] = nil
      sent_zoom[bufnr] = nil
      M.cursor(bufnr)
      local _, open_err = vim.ui.open(result.url)
      if open_err then
        vim.notify("Lsg live: " .. open_err, vim.log.levels.WARN)
      end
    end)
  end, bufnr)
end

return M
