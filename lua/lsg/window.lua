-- The window a page opens in. A window with 'winfixbuf' keeps its buffer, as a reader keeps a
-- lesson of the book beside the page they edit, so a page opened from it goes to another window,
-- as `:help 'winfixbuf'` asks of commands that change a window's buffer. Neovim's own `:cnext`
-- does the same: from a window with 'winfixbuf' it jumps in another window, and splits when there
-- is none. This follows `:cnext`, but splits vertically, so the page opens beside the window it
-- came from.
local M = {}

-- Whether `win` is a window of files that may show another buffer: not floating, not a special
-- buffer such as the quickfix list or a file explorer, and without 'winfixbuf'.
---@param win integer
local function free(win)
  return win ~= 0
    and vim.api.nvim_win_is_valid(win)
    and vim.api.nvim_win_get_config(win).relative == ""
    and not vim.wo[win].winfixbuf
    and vim.bo[vim.api.nvim_win_get_buf(win)].buftype == ""
end

-- Makes the current window one that may show `bufnr`, and returns it. In a window without
-- 'winfixbuf', or one that already shows `bufnr`, nothing changes. Otherwise the cursor moves to a
-- window that shows `bufnr`, else to the previous window, else to the window whose buffer was used
-- last, and when no window is free it goes to a new split, which Neovim opens without
-- 'winfixbuf'.
---@param bufnr? integer
---@return integer
function M.for_buffer(bufnr)
  local current = vim.api.nvim_get_current_win()
  if not vim.wo[current].winfixbuf then
    return current
  end
  if bufnr and bufnr > 0 then
    if vim.api.nvim_win_get_buf(current) == bufnr then
      return current
    end
    for _, win in ipairs(vim.fn.win_findbuf(bufnr)) do
      if vim.api.nvim_win_get_tabpage(win) == vim.api.nvim_get_current_tabpage() then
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
  vim.cmd("vsplit")
  return vim.api.nvim_get_current_win()
end

return M
