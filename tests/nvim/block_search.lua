-- `\k` in LazyVim, on pages/Recipes.md of a copy of the LSP fixture garden: snacks.nvim's picker
-- searches the text of every block as you type, each row shows the block's text with the typed
-- words highlighted and then its page and the blocks above it, and Enter opens the page at the block.
-- Run by `mise run nvim:lazyvim-check`.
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
vim.cmd("edit pages/Fruit.md")
vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50)
local key = vim.g.maplocalleader .. "k"
if not vim.wait(5000, function()
  return vim.fn.maparg(key, "n", false, true).buffer == 1
end, 50) then
  fail(key .. " is not set in a garden buffer")
end
vim.api.nvim_feedkeys(vim.keycode(key), "x", false)

local picker
if not vim.wait(10000, function()
  picker = Snacks.picker.get({ source = "lsg_blocks" })[1]
  return picker ~= nil
end, 50) then
  fail(key .. " opened no block search picker")
end
picker.input:set("", "cellar four")
picker:find()
local items
if not vim.wait(10000, function()
  items = picker:items()
  return not picker:is_active() and #items > 0
end, 50) then
  fail("the picker found no block for cellar four; messages: " .. vim.fn.execute("messages"))
end

local row, highlighted = {}, {}
for _, part in ipairs(picker.format(items[1], picker)) do
  row[#row + 1] = part[1]
  if part[2] == "SnacksPickerMatch" then
    highlighted[#highlighted + 1] = part[1]
  end
end
row = table.concat(row)
if row ~= "Peel four [[Malus]] from the cellar.  (Recipes › Apple cake #[[multi word]] #swe…)" then
  fail("the picker's row is " .. row)
end
table.sort(highlighted)
if table.concat(highlighted, ",") ~= "cellar,four" then
  fail("the row highlights " .. vim.inspect(highlighted))
end
say("the picker shows " .. row .. " with cellar and four highlighted")

picker:action("confirm")
if not vim.wait(5000, function()
  return vim.fs.basename(vim.api.nvim_buf_get_name(0)) == "Recipes.md"
end, 50) then
  fail("Enter opened " .. vim.api.nvim_buf_get_name(0))
end
local line = vim.api.nvim_get_current_line()
if not line:find("Peel four", 1, true) then
  fail("Enter put the cursor on " .. line)
end
say("Enter opens the block's page at the block: " .. vim.trim(line))
vim.cmd("qall!")
