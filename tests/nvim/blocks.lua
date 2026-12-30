-- `:Lsg blocks` and `\k` with the plugin's defaults and no snacks.nvim, on a copy of the LSP
-- fixture garden: the words typed find a block by text on any of its lines, the list shows each
-- block's text and then its page and the blocks above it, and choosing a block opens its page at the block.
-- Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end

-- Runs `run`, answers the input prompt with `typed` and the list with its first entry, and returns
-- what the list offered.
local function search(run, typed)
  local offered
  local input, select = vim.ui.input, vim.ui.select
  vim.ui.input = function(_, on_confirm)
    on_confirm(typed)
  end
  vim.ui.select = function(items, opts, on_choice)
    offered = vim.tbl_map(opts.format_item, items)
    on_choice(items[1])
  end
  run()
  local ok = vim.wait(10000, function()
    return offered ~= nil
  end, 50)
  vim.ui.input, vim.ui.select = input, select
  if not ok then
    fail("the block search offered no list for " .. tostring(typed))
  end
  return offered
end

-- A word on the block's second line, a property Logseq shows.
local offered = search(function()
  vim.cmd("Lsg blocks serves 8")
end)
if #offered ~= 1 or offered[1] ~= "Apple cake #[[multi word]] #sweet type:: recipe serves:: 8  (Recipes)" then
  fail(":Lsg blocks serves 8 offered " .. vim.inspect(offered))
end
say(":Lsg blocks finds a word on a block's later line: " .. offered[1])

-- The key, from another page, finds a child block under its page and parent.
vim.cmd("edit pages/Fruit.md")
vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50)
vim.wait(5000, function()
  return vim.fn.maparg("\\k", "n", false, true).buffer == 1
end, 50)
offered = search(function()
  vim.api.nvim_feedkeys("\\k", "x", false)
end, "cellar four")
if offered[1] ~= "Peel four [[Malus]] from the cellar.  (Recipes › Apple cake #[[multi word]] #swe…)" then
  fail("\\k offered " .. vim.inspect(offered))
end
if not vim.wait(5000, function()
  return vim.fs.basename(vim.api.nvim_buf_get_name(0)) == "Recipes.md"
end, 50) then
  fail("choosing a block opened " .. vim.api.nvim_buf_get_name(0))
end
local line = vim.api.nvim_get_current_line()
if not line:find("Peel four", 1, true) then
  fail("choosing a block put the cursor on " .. line)
end
say("\\k opens the chosen block's page at the block: " .. vim.trim(line))
vim.cmd("qall!")
