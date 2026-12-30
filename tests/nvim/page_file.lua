-- `\o`, `\O` and `\yf` with the plugin's defaults, on a copy of the LSP fixture garden: open the
-- page's file in its app, show it in its folder and copy its path, warn `No file found` for a page
-- with no file, and in the Journals view act on the journal or linked reference under the cursor. Run by
-- `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden = vim.uv.fs_realpath(vim.fn.getcwd())

local function edit(file)
  vim.cmd("edit " .. vim.fn.fnameescape(file))
  if not vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
  end, 50) then
    fail("no logseq_gardener client attached to " .. file)
  end
end

-- Record what would open, in place of the system's programs.
local opened = {}
vim.ui.open = function(target)
  opened[#opened + 1] = { "ui.open", target }
  return nil, nil
end
local system = vim.system
vim.system = function(argv, opts, on_exit)
  if argv[1] == "open" or argv[1] == "explorer.exe" then
    opened[#opened + 1] = argv
    return {}
  end
  return system(argv, opts, on_exit)
end
local warnings = {}
local notify = vim.notify
vim.notify = function(message, level)
  if level == vim.log.levels.WARN then
    warnings[#warnings + 1] = message
  end
end

local function press(keys)
  vim.api.nvim_feedkeys(vim.keycode(keys), "mx", false)
end

local function real(path)
  return vim.uv.fs_realpath(path) or path
end

edit("pages/Fruit___Apple.md")
local apple = garden .. "/pages/Fruit___Apple.md"

press("\\o")
if not opened[1] or opened[1][1] ~= "ui.open" or real(opened[1][2]) ~= apple then
  fail("\\o opened " .. vim.inspect(opened))
end
say("\\o opened pages/Fruit___Apple.md with vim.ui.open")

opened = {}
press("\\O")
local shown = opened[1]
local expected
if vim.fn.has("mac") == 1 then
  expected = shown and shown[1] == "open" and shown[2] == "-R" and real(shown[3]) == apple
elseif vim.fn.has("win32") == 1 then
  expected = shown and shown[1] == "explorer.exe"
else
  expected = shown and shown[1] == "ui.open" and real(shown[2]) == garden .. "/pages"
end
if not expected then
  fail("\\O opened " .. vim.inspect(opened))
end
say("\\O showed pages/Fruit___Apple.md in its folder")

vim.fn.setreg('"', "")
press("\\yf")
if real(vim.fn.getreg('"')) ~= apple then
  fail("\\yf copied " .. vim.inspect(vim.fn.getreg('"')))
end
say("\\yf copied the full path of pages/Fruit___Apple.md")

-- A page with no file yet warns and opens nothing.
vim.cmd("Lsg page Plum")
vim.wait(10000, function()
  return vim.api.nvim_buf_get_name(0):match("Plum%.md$") ~= nil
end, 50)
opened, warnings = {}, {}
vim.fn.setreg('"', "")
press("\\o")
vim.cmd("Lsg path")
if #opened > 0 or warnings[1] ~= "No file found" or warnings[2] ~= "No file found" or vim.fn.getreg('"') ~= "" then
  fail(("a page with no file opened %s, warned %s and copied %q"):format(
    vim.inspect(opened), vim.inspect(warnings), vim.fn.getreg('"')))
end
say("\\o and :Lsg path on a page with no file warned No file found")

-- In the Journals view, the journal under the cursor.
vim.cmd("Lsg journals")
local view = vim.api.nvim_get_current_buf()
local journal = garden .. "/journals/2026_01_03.md"
local found = vim.wait(20000, function()
  for line = 1, vim.api.nvim_buf_line_count(view) do
    vim.api.nvim_win_set_cursor(0, { line, 0 })
    local file = require("lsg.journals").file_at(view)
    if file and real(file) == journal then
      return true
    end
  end
  return false
end, 100)
if not found then
  fail("no line of the Journals view gave journals/2026_01_03.md")
end
opened = {}
vim.cmd("Lsg open")
if not opened[1] or real(opened[1][2]) ~= journal then
  fail(":Lsg open in the Journals view opened " .. vim.inspect(opened))
end
say(":Lsg open in the Journals view opened the journal under the cursor")

-- A linked reference from pages/Recipes.md: the page that holds it.
local recipes = garden .. "/pages/Recipes.md"
local on_reference = false
for line = 1, vim.api.nvim_buf_line_count(view) do
  vim.api.nvim_win_set_cursor(0, { line, 0 })
  local file = require("lsg.journals").file_at(view)
  if file and real(file) == recipes then
    on_reference = true
    break
  end
end
if not on_reference then
  fail("no line of the Journals view gave the linked reference in pages/Recipes.md")
end
opened = {}
vim.cmd("Lsg open")
if not opened[1] or real(opened[1][2]) ~= recipes then
  fail(":Lsg open on a linked reference opened " .. vim.inspect(opened))
end
say(":Lsg open on a linked reference in the Journals view opened pages/Recipes.md")

-- A line that opens nothing, such as the line between two journals, names no page.
local empty
for line = 1, vim.api.nvim_buf_line_count(view) do
  vim.api.nvim_win_set_cursor(0, { line, 0 })
  if not require("lsg.journals").place_under_cursor(view) then
    empty = line
    break
  end
end
if empty then
  opened, warnings = {}, {}
  vim.cmd("Lsg open")
  if #opened > 0 or warnings[1] ~= "No page under the cursor" then
    fail(("line %d of the Journals view opened %s and warned %s"):format(empty, vim.inspect(opened), vim.inspect(warnings)))
  end
  say(":Lsg open on a line of the Journals view that opens nothing warned No page under the cursor")
else
  fail("every line of the Journals view opens a page; the test needs a line that opens nothing")
end

vim.notify = notify
vim.cmd("qall!")
