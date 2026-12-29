-- The page's full name on the window's top line (`winbar`), so it stays in view while the buffer
-- scrolls. The line is an expression, so it fits each window's width as the window changes size.
-- `lsg` sets a window's `winbar` only when the window has none or has `lsg`'s own, and leaves a
-- top line that another plugin set.
local M = {}

-- The value `lsg` puts in `winbar`. Comparing a window's `winbar` with it tells `lsg`'s line from
-- another plugin's.
M.expr = "%!v:lua.require'lsg.winbar'.render()"

local SEPARATOR = " / "
local ELLIPSIS = "…"
-- Goes between the title and the text a plugin adds after it.
local AFTER = " · "

-- What plugins add after the title, by buffer and then plugin id: the client and the function
-- that fetches the text.
---@type table<integer, table<string, { client: vim.lsp.Client, fetch: fun(client: vim.lsp.Client, buf: integer, done: fun(text: string?)) }>>
local after = {}

-- The title, shortened from the front to fit `width` columns: `… / ` and then as many of the last
-- parts as fit. The last part, the page's own name, stays whole even when it alone is too wide.
-- `separator` goes between the parts, ` / ` when not given.
---@param title string
---@param width integer
---@param separator? string
---@return string
function M.fit(title, width, separator)
  local between = separator or SEPARATOR
  local parts = vim.split(title, "/", { plain = true })
  local full = table.concat(parts, between)
  if vim.fn.strdisplaywidth(full) <= width or #parts == 1 then
    return full
  end
  for first = 2, #parts do
    local text = ELLIPSIS .. between .. table.concat(parts, between, first)
    if vim.fn.strdisplaywidth(text) <= width or first == #parts then
      return text
    end
  end
  return full
end

-- Draws the top line of the window Neovim is drawing.
function M.render()
  local win = vim.g.statusline_winid or vim.api.nvim_get_current_win()
  if not vim.api.nvim_win_is_valid(win) then
    return ""
  end
  local buf = vim.api.nvim_win_get_buf(win)
  local title = vim.b[buf].lsg_title
  if type(title) ~= "string" or title == "" then
    return ""
  end
  -- The text plugins add, in plugin id order, which keeps its place as the title shortens.
  local extra = ""
  local texts = vim.b[buf].lsg_title_after
  if type(texts) == "table" then
    for _, text in vim.spairs(texts) do
      if type(text) == "string" and text ~= "" then
        extra = extra .. AFTER .. text
      end
    end
  end
  local width = vim.api.nvim_win_get_width(win) - 1 - vim.fn.strdisplaywidth(extra)
  local fitted = M.fit(title, width)
  -- A page name wider than the room left is cut at its end, so the added text stays in view.
  if extra ~= "" and vim.fn.strdisplaywidth(fitted) > width then
    fitted = vim.fn.strcharpart(fitted, 0, math.max(width - 1, 0)) .. ELLIPSIS
  end
  -- `%` starts a statusline item, so a `%` in a page name is doubled.
  return " " .. (fitted .. extra):gsub("%%", "%%%%")
end

-- Whether the window's top line is free for `lsg`: empty, or `lsg`'s own.
-- `winbar` is global-local: a plugin such as lualine may set the global value, which a window
-- shows while its own value is empty.
local function ours_or_empty(win)
  local here = vim.api.nvim_get_option_value("winbar", { scope = "local", win = win })
  if here == M.expr then
    return true
  end
  return here == "" and vim.go.winbar == ""
end

-- Sets or clears `lsg`'s top line in `win`, from the buffer it shows and the `winbar` setting.
---@param win integer
function M.update(win)
  if not vim.api.nvim_win_is_valid(win) or not ours_or_empty(win) then
    return
  end
  local buf = vim.api.nvim_win_get_buf(win)
  local want = require("lsg").config.winbar and type(vim.b[buf].lsg_title) == "string"
  local value = want and M.expr or ""
  if vim.wo[win].winbar ~= value then
    vim.wo[win].winbar = value
  end
end

-- Updates every window.
function M.refresh()
  for _, win in ipairs(vim.api.nvim_list_wins()) do
    M.update(win)
  end
end

-- Updates the windows that show the buffer, and redraws their top lines, since a changed title or
-- stage leaves `winbar` itself unchanged.
local function update_buffer(buf)
  for _, win in ipairs(vim.fn.win_findbuf(buf)) do
    M.update(win)
    if not pcall(vim.api.nvim__redraw, { win = win, winbar = true }) then
      vim.cmd("redrawstatus!")
    end
  end
end

-- Fetches the text one plugin adds after the title and keeps it in `vim.b.lsg_title_after`.
local function fetch_after(buf, id)
  local entry = (after[buf] or {})[id]
  if not entry then
    return
  end
  entry.fetch(entry.client, buf, function(text)
    if not vim.api.nvim_buf_is_valid(buf) or (after[buf] or {})[id] ~= entry then
      return
    end
    local texts = vim.b[buf].lsg_title_after or {}
    texts[id] = text
    vim.b[buf].lsg_title_after = texts
    update_buffer(buf)
  end)
end

-- Lets a plugin's Neovim part add text after the title of a page on `lsg`'s top line. `fetch`
-- gets the text, or nil for none, and runs now and whenever the title is fetched again.
---@param buf integer
---@param id string the plugin's id
---@param client vim.lsp.Client
---@param fetch fun(client: vim.lsp.Client, buf: integer, done: fun(text: string?))
function M.add_after(buf, id, client, fetch)
  after[buf] = after[buf] or {}
  after[buf][id] = { client = client, fetch = fetch }
  if type(vim.b[buf].lsg_title) == "string" then
    fetch_after(buf, id)
  end
end

-- Takes away the text a plugin added after the title.
---@param buf integer
---@param id string
function M.remove_after(buf, id)
  if after[buf] then
    after[buf][id] = nil
  end
  local texts = vim.b[buf].lsg_title_after
  if type(texts) == "table" and texts[id] ~= nil then
    texts[id] = nil
    vim.b[buf].lsg_title_after = texts
  end
  update_buffer(buf)
end

-- Asks `lsg lsp` for the buffer's page title with `lsg.namespace`, keeps it in `vim.b.lsg_title`,
-- and updates the windows that show the buffer. A journal or a file that is not a page gets none.
-- A page's title brings what plugins add after it.
---@param client vim.lsp.Client
---@param buf integer
local function fetch(client, buf)
  client:request("workspace/executeCommand", {
    command = "lsg.namespace",
    arguments = { { textDocument = { uri = vim.uri_from_bufnr(buf) } } },
  }, function(err, answer)
    if not vim.api.nvim_buf_is_valid(buf) then
      return
    end
    local name = not err and answer ~= vim.NIL and answer and answer.name
    vim.b[buf].lsg_title = type(name) == "string" and name or nil
    update_buffer(buf)
    if vim.b[buf].lsg_title then
      for id in pairs(after[buf] or {}) do
        fetch_after(buf, id)
      end
    end
  end, buf)
end

-- Fetches the buffer's title when `lsg lsp` attaches and after each save, since a save can change
-- the page's `title::`.
---@param client vim.lsp.Client
---@param buf integer
function M.attach(client, buf)
  if not client:supports_method("workspace/executeCommand") then
    return
  end
  local group = require("lsg").group
  vim.api.nvim_clear_autocmds({ group = group, buffer = buf, event = "BufWritePost" })
  fetch(client, buf)
  vim.api.nvim_create_autocmd("BufWritePost", {
    group = group,
    buffer = buf,
    callback = function()
      fetch(client, buf)
    end,
  })
end

-- Sets or clears the top line each time a buffer enters a window, so a buffer outside the garden
-- does not keep a garden page's line.
function M.setup()
  vim.api.nvim_create_autocmd("BufWinEnter", {
    group = require("lsg").group,
    callback = function()
      M.update(vim.api.nvim_get_current_win())
    end,
  })
end

-- Turns the top line on or off in every window.
---@param on boolean
function M.set(on)
  require("lsg").config.winbar = on
  M.refresh()
end

return M
