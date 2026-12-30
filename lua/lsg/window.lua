-- The window a page opens in. A window with 'winfixbuf' keeps its buffer, as a reader keeps a
-- lesson of the book beside the page they edit, so a page opened from it goes to another window.
-- `:help 'winfixbuf'` says `:cnext` skips such a window, and Neovim's `:cnext` jumps in another
-- window and splits when there is none. This follows `:cnext`, but splits vertically, so the page
-- opens beside the window it came from. The order in which it tries the other windows, the
-- previous window and then the rest by when their buffer was last used, skipping floating windows
-- and special buffers, comes from the main-window search of snacks.nvim's picker
-- (`snacks.picker.core.main`).
local M = {}

-- Whether `win` is a window of the current tab page that is not floating.
---@param win integer
local function tiled(win)
  return win ~= 0
    and vim.api.nvim_win_is_valid(win)
    and vim.api.nvim_win_get_tabpage(win) == vim.api.nvim_get_current_tabpage()
    and vim.api.nvim_win_get_config(win).relative == ""
end

-- Whether `win` is a window of files that may show another buffer: not floating, not a special
-- buffer such as the quickfix list or a file explorer, and without 'winfixbuf'.
---@param win integer
local function free(win)
  return tiled(win) and not vim.wo[win].winfixbuf and vim.bo[vim.api.nvim_win_get_buf(win)].buftype == ""
end

-- The path with its symbolic links resolved, or as written when it does not exist.
---@param path string
---@return string
local function real(path)
  return vim.fs.normalize(vim.uv.fs_realpath(path) or path)
end

-- Whether the buffer is a page of the book's copy, which `:Lsg tutorial` opens. Neovim can name the
-- buffer by a different path to the same folder than `stdpath("data")` gives, such as macOS's
-- /private/var for /var, so both paths are compared with their symbolic links resolved.
---@param bufnr integer
function M.in_book(bufnr)
  local name = vim.api.nvim_buf_get_name(bufnr)
  local book = real(require("lsg.tutorial").copy())
  return name ~= "" and real(name):sub(1, #book + 1) == book .. "/"
end

-- Moves the cursor out of a window with 'winfixbuf' to another window that may show a page, and
-- returns that window. With `bufnr`, a window that already shows it comes first. In a window
-- without 'winfixbuf' nothing changes. The window tried last is a new split, which Neovim opens
-- without 'winfixbuf'.
---@param bufnr? integer
---@return integer
function M.leave_fixed(bufnr)
  local current = vim.api.nvim_get_current_win()
  if not vim.wo[current].winfixbuf then
    return current
  end
  if bufnr and bufnr > 0 then
    for _, win in ipairs(vim.fn.win_findbuf(bufnr)) do
      if tiled(win) then
        vim.api.nvim_set_current_win(win)
        return win
      end
    end
  end
  local candidates = { vim.fn.win_getid(vim.fn.winnr("#")) }
  local wins = vim.api.nvim_tabpage_list_wins(0)
  table.sort(wins, function(a, b)
    return vim.fn.getbufinfo(vim.api.nvim_win_get_buf(a))[1].lastused
      > vim.fn.getbufinfo(vim.api.nvim_win_get_buf(b))[1].lastused
  end)
  vim.list_extend(candidates, wins)
  for _, win in ipairs(candidates) do
    if free(win) then
      vim.api.nvim_set_current_win(win)
      return win
    end
  end
  -- A terminal too narrow for a vertical split still has room for a horizontal one.
  if not pcall(vim.cmd, "vsplit") then
    vim.cmd("split")
  end
  return vim.api.nvim_get_current_win()
end

-- From a lesson of the book kept with 'winfixbuf', moves the cursor to the reader's page, as
-- `leave_fixed` chooses it, so a command that opens a journal or a page asks the reader's graph
-- and not the book's. Elsewhere nothing changes.
function M.leave_lesson()
  local current = vim.api.nvim_get_current_win()
  if vim.wo[current].winfixbuf and M.in_book(vim.api.nvim_win_get_buf(current)) then
    M.leave_fixed()
  end
end

-- Makes the current window one that may show `bufnr`, and returns it with a function to call once
-- `bufnr` is in it. In a window without 'winfixbuf', or one that already shows `bufnr`, nothing
-- changes. From one lesson of the book to another, the lesson's window keeps 'winfixbuf' and moves
-- to the new lesson, so the reader's page stays where it is: the window lets go of 'winfixbuf'
-- until the function is called. Otherwise the cursor moves as `leave_fixed` moves it.
---@param bufnr integer
---@return integer, fun()
function M.for_buffer(bufnr)
  local current = vim.api.nvim_get_current_win()
  local done = function() end
  if not vim.wo[current].winfixbuf or vim.api.nvim_win_get_buf(current) == bufnr then
    return current, done
  end
  if bufnr > 0 and M.in_book(bufnr) and M.in_book(vim.api.nvim_win_get_buf(current)) then
    vim.wo[current].winfixbuf = false
    return current, function()
      if vim.api.nvim_win_is_valid(current) then
        vim.wo[current].winfixbuf = true
      end
    end
  end
  return M.leave_fixed(bufnr), done
end

return M
