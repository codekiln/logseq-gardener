-- `:Lsg asset`, `\U` and a dropped file's path on a copy of the LSP fixture garden, which has no
-- `assets/` folder: the file is copied where `lsg.addAsset` says and the link goes after the
-- cursor; a missing file, a relative path and a paste in Insert mode change nothing in
-- `assets/`. Run by `mise run lsp:nvim-check`.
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

local garden = vim.uv.fs_realpath(vim.fn.getcwd())
if vim.uv.fs_stat(garden .. "/assets") then
  fail("the fixture copy already has assets/")
end

-- Files outside the garden, standing in for a downloads folder.
local elsewhere = vim.fn.tempname()
vim.fn.mkdir(elsewhere, "p")
local function make(name, data)
  local file = assert(io.open(elsewhere .. "/" .. name, "wb"))
  file:write(data)
  file:close()
  return elsewhere .. "/" .. name
end
local pdf = make("report.pdf", "%PDF-1.4 stand-in\0\1")
local docx = make("notes.docx", "docx bytes")
local photo = make("My photo.png", "\137PNG stand-in")
local bracketed = make("My photo [1].png", "\137PNG bracket")

local warnings = {}
local notify = vim.notify
vim.notify = function(message, level)
  if level == vim.log.levels.WARN then
    table.insert(warnings, message)
  end
  return notify(message, level)
end

local function assets()
  local names = {}
  if vim.uv.fs_stat(garden .. "/assets") then
    for name in vim.fs.dir(garden .. "/assets") do
      table.insert(names, name)
    end
  end
  table.sort(names)
  return names
end

local function read(path)
  local file = assert(io.open(path, "rb"))
  local data = file:read("*a")
  file:close()
  return data
end

vim.cmd("edit journals/2026_01_02.md")
if not vim.wait(10000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no client on the journal")
end
local journal = vim.api.nvim_get_current_buf()

-- Start a fresh line `- See` with the cursor on its last character, and wait for `action` to
-- change it. Answers the line.
local function on_new_line(action)
  local last = vim.api.nvim_buf_line_count(journal)
  vim.api.nvim_buf_set_lines(journal, last, last, false, { "- See" })
  vim.api.nvim_win_set_cursor(0, { last + 1, 4 })
  vim.o.undolevels = vim.o.undolevels
  action()
  vim.wait(10000, function()
    return vim.api.nvim_buf_get_lines(journal, last, last + 1, false)[1] ~= "- See"
  end, 50)
  return vim.api.nvim_buf_get_lines(journal, last, last + 1, false)[1], last
end

-- :Lsg asset with a path, ~ expanded.
local home = vim.env.HOME
vim.env.HOME = elsewhere
local line, last = on_new_line(function()
  vim.cmd("Lsg asset ~/report.pdf")
end)
vim.env.HOME = home
local ms = line:match("^%- See!%[report%.pdf%]%(%.%./assets/report_(%d+)_0%.pdf%)$")
if not ms then
  fail(":Lsg asset left the line " .. vim.inspect(line) .. ", warnings: " .. vim.inspect(warnings))
end
local name = "report_" .. ms .. "_0.pdf"
if not vim.deep_equal(assets(), { name }) or read(garden .. "/assets/" .. name) ~= read(pdf) then
  fail("assets/ holds " .. vim.inspect(assets()))
end
local cursor = vim.api.nvim_win_get_cursor(0)
if cursor[1] ~= last + 1 or cursor[2] ~= #line - 1 then
  fail("the cursor is at " .. vim.inspect(cursor) .. " after :Lsg asset")
end
vim.cmd("silent undo")
if vim.api.nvim_buf_get_lines(journal, last, last + 1, false)[1] ~= "- See" then
  fail("one undo leaves " .. vim.inspect(vim.api.nvim_buf_get_lines(journal, last, last + 1, false)))
end
say(":Lsg asset ~/report.pdf copies the file to assets/" .. name .. " and puts its link after the cursor, undone in one step")

-- A name with a space written `\ ` and a bracket, which is no pattern.
line = on_new_line(function()
  vim.cmd("Lsg asset " .. vim.fn.fnameescape(bracketed))
end)
ms = line:match("^%- See!%[My photo %[1%]%.png%]%(%.%./assets/My_photo_%[1%]_(%d+)_0%.png%)$")
if not ms or read(garden .. "/assets/My_photo_[1]_" .. ms .. "_0.png") ~= read(bracketed) then
  fail(":Lsg asset with an escaped space and a bracket left the line " .. vim.inspect(line) .. ", warnings: " .. vim.inspect(warnings))
end
say(":Lsg asset with a backslash before each space and a [1] in the name copies that file")

-- \U types the command, and the path completes.
if vim.fn.maparg("\\U", "n", false, true).desc ~= "Logseq Upload an asset (any file to assets/)" then
  fail("\\U is " .. vim.inspect(vim.fn.maparg("\\U", "n", false, true)))
end
-- The key feeds `:Lsg asset ` to the command line; catch the keys instead of typing them.
local fed
local feedkeys = vim.api.nvim_feedkeys
vim.api.nvim_feedkeys = function(keys)
  fed = keys
end
vim.fn.maparg("\\U", "n", false, true).callback()
vim.api.nvim_feedkeys = feedkeys
if fed ~= ":Lsg asset " then
  fail("\\U types " .. vim.inspect(fed))
end
local completion = require("lsg.commands").complete(elsewhere .. "/rep", "Lsg asset " .. elsewhere .. "/rep")
if not vim.deep_equal(completion, { vim.fn.fnameescape(pdf) }) then
  fail(":Lsg asset completes " .. vim.inspect(completion))
end
local spaced = require("lsg.commands").complete(elsewhere .. "/My", "Lsg asset " .. elsewhere .. "/My")
if not vim.deep_equal(spaced, { vim.fn.fnameescape(bracketed), vim.fn.fnameescape(photo) }) then
  fail(":Lsg asset completes a name with a space as " .. vim.inspect(spaced))
end
say("\\U is mapped as Upload an asset, and :Lsg asset completes file names, escaping a space")

-- A dropped file: the terminal pastes its path in Normal mode.
line = on_new_line(function()
  vim.paste({ docx }, -1)
end)
ms = line:match("^%- See%[notes%.docx%]%(%.%./assets/notes_(%d+)_0%.docx%)$")
if not ms or read(garden .. "/assets/notes_" .. ms .. "_0.docx") ~= read(docx) then
  fail("a dropped path left the line " .. vim.inspect(line) .. ", warnings: " .. vim.inspect(warnings))
end
say("a pasted path in Normal mode copies notes.docx to assets/ and links it without !")

-- A file URI with %20, as many file managers copy a file.
line = on_new_line(function()
  vim.paste({ vim.uri_from_fname(photo), "" }, -1)
end)
ms = line:match("^%- See!%[My photo%.png%]%(%.%./assets/My_photo_(%d+)_0%.png%)$")
if not ms then
  fail("a pasted file URI left the line " .. vim.inspect(line) .. ", warnings: " .. vim.inspect(warnings))
end
say("a pasted file:// URI with %20 copies My photo.png to assets/My_photo_" .. ms .. "_0.png")

-- A terminal's backslash before a space.
line = on_new_line(function()
  vim.paste({ "'" .. photo:gsub(" ", "\\ ") .. "'" }, -1)
end)
if not line:match("^%- See!%[My photo%.png%]") then
  fail("a quoted path with an escaped space left the line " .. vim.inspect(line))
end
say("a quoted path with a backslash before its space copies the file")

-- What stays text: a missing file, a relative path, a paste in Insert mode.
local count = #assets()
warnings = {}
local before = vim.api.nvim_buf_get_lines(journal, 0, -1, false)
vim.cmd("Lsg asset /nowhere/missing.pdf")
vim.wait(1000, function()
  return #warnings > 0
end, 50)
if not vim.deep_equal(vim.api.nvim_buf_get_lines(journal, 0, -1, false), before) or #assets() ~= count then
  fail(":Lsg asset of a missing file changed the buffer or assets/")
end
if not (warnings[1] or ""):find("missing.pdf", 1, true) then
  fail(":Lsg asset of a missing file warned " .. vim.inspect(warnings))
end
say(":Lsg asset of a missing file warns with the server's message and changes nothing")

before = vim.api.nvim_buf_get_lines(journal, 0, -1, false)
vim.paste({ pdf, docx }, -1)
if #assets() ~= count or #vim.api.nvim_buf_get_lines(journal, 0, -1, false) ~= #before + 1 then
  fail("a paste of two paths added a file or did not go in as text")
end
vim.cmd("silent undo")
if require("lsg.commands").dropped_file("pages/Recipes.md") then
  fail("a relative path counts as a dropped file")
end
vim.api.nvim_win_set_cursor(0, { 1, 0 })
-- Insert mode starts once this script returns and Neovim reads the typed `i`, so the rest of the
-- test runs when Insert mode begins.
vim.api.nvim_create_autocmd("InsertEnter", {
  once = true,
  callback = function()
    vim.schedule(function()
      local ok, err = pcall(function()
        if vim.api.nvim_get_mode().mode ~= "i" then
          fail("the test is in mode " .. vim.api.nvim_get_mode().mode .. " and not Insert mode")
        end
        vim.paste({ pdf }, -1)
        vim.cmd("stopinsert")
        if #assets() ~= count or not vim.api.nvim_buf_get_lines(journal, 0, 1, false)[1]:find(pdf, 1, true) then
          fail("a paste in Insert mode added a file or left out the path")
        end
        say("a relative path and a paste in Insert mode stay text")
      end)
      if not ok then
        fail(tostring(err))
      end
      vim.cmd("qall!")
    end)
  end,
})
vim.api.nvim_feedkeys("i", "n", false)
