-- `\~` opens the graph's home page, as Logseq's `g h` does, on a copy of the LSP fixture garden
-- whose logseq/config.edn sets `:default-home {:page "fruit" :sidebar ["Fruit/Apple" "Contents"]}`:
-- the home page in the current window and the sidebar pages in a column on the right, the last name
-- on top, as Logseq stacks them. With no home page, the Journals view opens. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function type_keys(keys)
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

-- The file each window of the tab shows, relative to the garden, in window order.
local function shown()
  local garden = vim.uv.fs_realpath(vim.fn.getcwd())
  local names = {}
  for _, win in ipairs(vim.api.nvim_tabpage_list_wins(0)) do
    local name = vim.api.nvim_buf_get_name(vim.api.nvim_win_get_buf(win))
    local real = vim.uv.fs_realpath(vim.fn.fnamemodify(name, ":h"))
    names[#names + 1] = real and (real .. "/" .. vim.fn.fnamemodify(name, ":t")):sub(#garden + 2) or name
  end
  return table.concat(names, ", ")
end

if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 })[1]

local want = "pages/Fruit.md, pages/Contents.md, pages/Fruit___Apple.md"
type_keys("\\~")
if not vim.wait(20000, function()
  return shown() == want
end, 50) then
  fail("\\~ left the windows showing " .. shown() .. ", expected " .. want)
end
if vim.api.nvim_buf_get_name(0):sub(-#"/pages/Fruit.md") ~= "/pages/Fruit.md" then
  fail("\\~ left the cursor in " .. vim.api.nvim_buf_get_name(0))
end
local home = vim.api.nvim_get_current_win()
local column = vim.api.nvim_tabpage_list_wins(0)[2]
if vim.api.nvim_win_get_position(column)[2] <= vim.api.nvim_win_get_position(home)[2] then
  fail("the sidebar pages did not open to the right of the home page")
end
local contents = vim.fn.bufnr("pages/Contents.md")
if not vim.deep_equal(vim.api.nvim_buf_get_lines(contents, 0, -1, false), { "-" }) or vim.bo[contents].modified then
  fail("Contents, which has no file, did not open holding one unsaved empty bullet")
end
io.stdout:write("\\~ opened " .. want .. ", the sidebar pages in a column on the right\n")

-- Again from another page: the home page opens, and the sidebar pages already shown stay as
-- they are.
vim.cmd.edit("pages/Recipes.md")
type_keys("\\~")
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_name(0):sub(-#"/pages/Fruit.md") == "/pages/Fruit.md"
end, 50) or shown() ~= want then
  fail("\\~ again left the windows showing " .. shown())
end
io.stdout:write("\\~ again opened the home page and no second sidebar\n")

-- From a sidebar window, the home page opens on the left and the sidebar page stays.
vim.api.nvim_set_current_win(column)
type_keys("\\~")
vim.wait(2000, function()
  return false
end, 50)
if shown() ~= want or vim.api.nvim_buf_get_name(0):sub(-#"/pages/Fruit.md") ~= "/pages/Fruit.md" then
  fail("\\~ from a sidebar window left the windows showing " .. shown() .. " with the cursor in " .. vim.api.nvim_buf_get_name(0))
end
io.stdout:write("\\~ from a sidebar window kept the windows as they were\n")

-- With no home page, the Journals view opens in the current window.
vim.cmd("only")
require("lsg.home").show({ page = vim.NIL, sidebar = {}, journals = true }, client)
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_name(0):find("^lsg://journals") ~= nil
end, 50) then
  fail("with no home page the window shows " .. vim.api.nvim_buf_get_name(0))
end
io.stdout:write("with no home page, the Journals view opened\n")

-- With the journals off and no home page, the page list opens.
local commands = require("lsg.commands")
local page, listed = commands.page, false
commands.page = function(name)
  listed = name == nil
end
require("lsg.home").show({ page = vim.NIL, sidebar = {}, journals = false }, client)
commands.page = page
if not listed then
  fail("with the journals off and no home page, :Lsg page did not start")
end
io.stdout:write("with the journals off and no home page, :Lsg page started\n")
vim.cmd("qall!")
