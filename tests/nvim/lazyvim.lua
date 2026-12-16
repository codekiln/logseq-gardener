-- lsg's Neovim plugin inside LazyVim, on pages/Recipes.md of a copy of the LSP fixture garden.
-- Run by `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

if not vim.g.lsg_check_other_init then
  fail("the second nvim-lspconfig init did not run, so the check does not test the clash it is for")
end

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(60000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached in LazyVim")
end
say("in LazyVim with a second nvim-lspconfig init, logseq_gardener attached to pages/Recipes.md")

if vim.g.maplocalleader ~= "\\" then
  fail("LazyVim's maplocalleader is " .. vim.inspect(vim.g.maplocalleader))
end
local map = vim.fn.maparg("\\jj", "n", false, true)
if map.buffer ~= 1 or map.desc ~= "Today's journal" then
  fail("\\jj is " .. vim.inspect(map))
end

if not vim.wait(20000, function()
  return vim.wo.foldexpr == "v:lua.vim.lsp.foldexpr()"
end, 50) then
  fail("the window's foldexpr is " .. vim.wo.foldexpr)
end
say("the window folds with vim.lsp.foldexpr()")

if LazyVim.format.enabled(buf) then
  fail("LazyVim would format pages/Recipes.md on save")
end
say("LazyVim will not format pages/Recipes.md on save")

vim.cmd("normal \\jj")
local today = os.date("%Y_%m_%d")
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
end, 50) then
  fail("\\jj opened " .. vim.api.nvim_buf_get_name(0))
end
say("\\jj opened journals/" .. today .. ".md")
vim.cmd("qall!")
