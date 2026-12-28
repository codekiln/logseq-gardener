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
  local title = vim.b[vim.api.nvim_win_get_buf(win)].lsg_title
  if type(title) ~= "string" or title == "" then
    return ""
  end
  -- `%` starts a statusline item, so a `%` in a page name is doubled.
  return " " .. M.fit(title, vim.api.nvim_win_get_width(win) - 1):gsub("%%", "%%%%")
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

-- Asks `lsg lsp` for the buffer's page title with `lsg.namespace`, keeps it in `vim.b.lsg_title`,
-- and updates the windows that show the buffer. A journal or a file that is not a page gets none.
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
    for _, win in ipairs(vim.fn.win_findbuf(buf)) do
      M.update(win)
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
