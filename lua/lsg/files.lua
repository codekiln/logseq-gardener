-- Acts on the page's file outside Neovim, as Logseq's `mod+d mod+a`, `mod+d mod+i` and its copy
-- file path command do: open it in the system's app for it, show it in its folder, copy its path.
--
-- Opening follows LazyVim's file explorer from snacks.nvim by Folke Lemaitre, Apache-2.0
-- licensed, whose `o` opens a file with Neovim's `vim.ui.open` and whose `y` copies its path:
-- https://github.com/folke/snacks.nvim/blob/f0b53692ff/lua/snacks/explorer/actions.lua#L120-L141
local M = {}

-- The page's file in `bufnr`, or in the Journals view the file of the line under the cursor. Nil,
-- after a `No file found` warning, when the page has no file on disk, as Logseq warns.
---@param bufnr? integer
---@return string?
function M.file(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local path
  if vim.startswith(vim.api.nvim_buf_get_name(bufnr), "lsg://journals") then
    path = require("lsg.journals").file_at(bufnr)
  elseif vim.bo[bufnr].buftype == "" then
    local name = vim.api.nvim_buf_get_name(bufnr)
    path = name ~= "" and vim.fn.fnamemodify(name, ":p") or nil
  end
  if not path or vim.fn.filereadable(path) == 0 then
    vim.notify("No file found", vim.log.levels.WARN)
    return nil
  end
  return path
end

local function open(target)
  local _, err = vim.ui.open(target)
  if err then
    vim.notify(("Could not open %s: %s"):format(target, err), vim.log.levels.ERROR)
  end
end

-- Opens the page's file in the app the system uses for it.
function M.open()
  local path = M.file()
  if path then
    open(path)
  end
end

-- Shows the page's file in its folder. macOS and Windows select the file, as Logseq does through
-- Electron; elsewhere the folder opens, which is what Electron does when it can't select a file.
function M.reveal()
  local path = M.file()
  if not path then
    return
  end
  local argv
  if vim.fn.has("mac") == 1 then
    argv = { "open", "-R", path }
  elseif vim.fn.has("win32") == 1 then
    argv = { "explorer.exe", "/select," .. path }
  end
  if not argv then
    open(vim.fn.fnamemodify(path, ":h"))
    return
  end
  local ok, err = pcall(vim.system, argv, { detach = true })
  if not ok then
    vim.notify(("Could not show %s in its folder: %s"):format(path, err), vim.log.levels.ERROR)
  end
end

-- Copies the full path of the page's file to the unnamed register and the system clipboard.
function M.copy_path()
  local path = M.file()
  if not path then
    return
  end
  vim.fn.setreg('"', path, "c")
  pcall(vim.fn.setreg, "+", path, "c")
  vim.notify(("Copied %s"):format(path), vim.log.levels.INFO)
end

return M
