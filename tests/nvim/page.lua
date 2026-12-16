-- `:Lsg page` with the plugin's defaults, on pages/Recipes.md of a copy of the LSP fixture garden
-- in a folder of a git repository: completion of page names, a page opened by its title and by an
-- alias, and new pages that open as a buffer holding one empty bullet with no file on disk. Run by
-- `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden_buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = garden_buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
local garden = vim.fn.getcwd()

local names = vim.fn.getcompletion("Lsg page Fruit/", "cmdline")
if not vim.tbl_contains(names, "Fruit/Apple") then
  fail(":Lsg page Fruit/ completes to " .. vim.inspect(names))
end
-- Neovim completes the last word, so a name with a space completes from that word.
local words = vim.fn.getcompletion("Lsg page multi w", "cmdline")
if not vim.tbl_contains(words, "word") then
  fail(":Lsg page multi w completes to " .. vim.inspect(words))
end
say(":Lsg page Fruit/ completes to " .. table.concat(names, ", ") .. ", and :Lsg page multi w to word")

-- Runs `:Lsg page name` and waits for the window to show `file`.
local function open(name, file)
  vim.cmd("Lsg page " .. name)
  local want = garden .. "/" .. file
  if not vim.wait(10000, function()
    return vim.api.nvim_buf_get_name(0) == want
  end, 50) then
    fail((":Lsg page %s showed %s, expected %s"):format(name, vim.api.nvim_buf_get_name(0), want))
  end
end

open("fruit/pear", "pages/Fruit___Pear.md")
say(":Lsg page fruit/pear opened pages/Fruit___Pear.md")
open("Malus", "pages/Fruit___Apple.md")
say(":Lsg page Malus opened pages/Fruit___Apple.md, the page with that alias")

local namespace = require("lsg.commands").page_names("", vim.api.nvim_get_current_buf()).namespace
if namespace ~= "Fruit/" then
  fail("the namespace of Fruit/Apple is " .. vim.inspect(namespace))
end
say("\\P on Fruit/Apple starts the name with Fruit/")

for _, page in ipairs({ { "Fruit/Plum", "pages/Fruit___Plum.md" }, { "Fruit/Quince/Seed", "pages/Fruit___Quince___Seed.md" } }) do
  open(page[1], page[2])
  if not vim.wait(5000, function()
    return vim.deep_equal(vim.api.nvim_buf_get_lines(0, 0, -1, false), { "-" })
  end, 50) then
    fail(page[2] .. " holds " .. vim.inspect(vim.api.nvim_buf_get_lines(0, 0, -1, false)))
  end
  if vim.uv.fs_stat(garden .. "/" .. page[2]) then
    fail(":Lsg page " .. page[1] .. " wrote " .. page[2])
  end
  say((":Lsg page %s opened a buffer at %s holding -, with no file on disk"):format(page[1], page[2]))
end
if vim.uv.fs_stat(garden .. "/pages/Fruit___Quince.md") then
  fail(":Lsg page Fruit/Quince/Seed wrote pages/Fruit___Quince.md")
end
say(":Lsg page Fruit/Quince/Seed made no file for Fruit/Quince")
vim.cmd("qall!")
