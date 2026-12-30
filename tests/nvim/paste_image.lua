-- `:Lsg image` and `\i` with stand-in clipboard tools on a copy of the LSP fixture garden, which
-- has no `assets/` folder: the image is saved where `lsg.assetLink` says and the link goes after
-- the cursor; text on the clipboard and a missing clipboard tool change nothing. Run by
-- `mise run lsp:nvim-check`.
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

-- Stand-ins for the clipboard tools that `lsg.clipboard` picks on Linux and macOS, ahead of
-- the real ones on PATH, so the test never reads the clipboard of the person who runs it. Each
-- answers from files in $LSG_CLIPBOARD_DIR, as tests/clipboard-stand-in/clipboard describes.
local clipboard_module = vim.api.nvim_get_runtime_file("lua/lsg/clipboard.lua", false)[1]
local root = vim.fs.dirname(vim.fs.dirname(vim.fs.dirname(clipboard_module)))
local stand_in = root .. "/tests/clipboard-stand-in/clipboard"
local bin = vim.fn.tempname()
vim.fn.mkdir(bin, "p")
for _, tool in ipairs({ "wl-paste", "pngpaste" }) do
  assert(vim.uv.fs_symlink(stand_in, bin .. "/" .. tool))
end
local clipboard_dir = vim.fn.tempname()
vim.env.LSG_CLIPBOARD_DIR = clipboard_dir
vim.env.PATH = bin .. ":" .. vim.env.PATH
vim.env.WAYLAND_DISPLAY = "wayland-stand-in"
vim.env.DISPLAY = nil
local tool = require("lsg.clipboard").tool()
if tool ~= "wl-paste" and tool ~= "pngpaste" then
  fail("lsg.clipboard picked " .. vim.inspect(tool) .. " and not a stand-in")
end

local png = "\137PNG\r\n\26\n" .. "stand-in image bytes\0\1\2"
-- Put `data` of the MIME type `type` on the stand-in clipboard.
local function copy(type, data)
  vim.fn.mkdir(clipboard_dir, "p")
  local file = assert(io.open(clipboard_dir .. "/clipboard.data", "wb"))
  file:write(data)
  file:close()
  vim.fn.writefile({ type }, clipboard_dir .. "/clipboard.type")
end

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
  for name in vim.fs.dir(garden .. "/assets") do
    table.insert(names, name)
  end
  table.sort(names)
  return names
end

-- Paste with \i into a journal, after the cursor.
vim.cmd("edit journals/2026_01_02.md")
if not vim.wait(10000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no client on the journal")
end
local journal = vim.api.nvim_get_current_buf()
local last = vim.api.nvim_buf_line_count(journal)
vim.api.nvim_buf_set_lines(journal, last, last, false, { "- See" })
vim.api.nvim_win_set_cursor(0, { last + 1, 4 })
-- Close the undo step of the setup, as typing in insert mode and leaving it would.
vim.o.undolevels = vim.o.undolevels
copy("image/png", png)
if vim.fn.maparg("\\i", "n", false, true).desc ~= "Logseq Paste clipboard image" then
  fail("\\i is " .. vim.inspect(vim.fn.maparg("\\i", "n", false, true)))
end
vim.api.nvim_feedkeys(vim.api.nvim_replace_termcodes("\\i", true, false, true), "x", false)
local pasted = vim.wait(10000, function()
  return vim.api.nvim_buf_get_lines(journal, last, last + 1, false)[1] ~= "- See"
end, 50)
local line = vim.api.nvim_buf_get_lines(journal, last, last + 1, false)[1]
local ms = line:match("^%- See!%[image%.png%]%(%.%./assets/image_(%d+)_0%.png%)$")
if not pasted or not ms then
  fail("\\i left the line " .. vim.inspect(line) .. ", warnings: " .. vim.inspect(warnings))
end
local name = "image_" .. ms .. "_0.png"
if not vim.deep_equal(assets(), { name }) then
  fail("assets/ holds " .. vim.inspect(assets()))
end
local saved = assert(io.open(garden .. "/assets/" .. name, "rb"))
local bytes = saved:read("*a")
saved:close()
if bytes ~= png then
  fail("the saved image differs from the clipboard's")
end
local cursor = vim.api.nvim_win_get_cursor(0)
if cursor[1] ~= last + 1 or cursor[2] ~= #line - 1 then
  fail("the cursor is at " .. vim.inspect(cursor) .. " after the paste")
end
vim.cmd("silent undo")
if vim.api.nvim_buf_get_lines(journal, last, last + 1, false)[1] ~= "- See" then
  fail("one undo leaves " .. vim.inspect(vim.api.nvim_buf_get_lines(journal, last, last + 1, false)))
end
say("\\i through a stand-in " .. tool .. " saves the clipboard's image as assets/" .. name .. " and puts ![image.png](../assets/" .. name .. ") after the cursor, undone in one step")

-- Text on the clipboard.
local before = vim.api.nvim_buf_get_lines(journal, 0, -1, false)
copy("text/plain;charset=utf-8", "some text")
warnings = {}
vim.cmd("Lsg image")
-- The warning comes when the command has finished.
if not vim.wait(20000, function()
  return warnings[1] ~= nil
end, 20) then
  fail(":Lsg image gave no warning")
end
if not vim.deep_equal(vim.api.nvim_buf_get_lines(journal, 0, -1, false), before) or #assets() ~= 1 then
  fail("text on the clipboard changed the buffer or assets/")
end
if not (warnings[1] or ""):find("holds no image", 1, true) then
  fail("text on the clipboard warned " .. vim.inspect(warnings))
end
say(":Lsg image with text on the clipboard warns and changes nothing")

-- No clipboard tool.
-- A PATH with no clipboard tool, so a real pngpaste on macOS stays out of the test too.
local path = vim.env.PATH
local empty = vim.fn.tempname()
vim.fn.mkdir(empty, "p")
vim.env.PATH = empty
copy("image/png", png)
warnings = {}
vim.cmd("Lsg image")
-- The warning comes when the command has finished.
if not vim.wait(20000, function()
  return warnings[1] ~= nil
end, 20) then
  fail(":Lsg image gave no warning")
end
if not vim.deep_equal(vim.api.nvim_buf_get_lines(journal, 0, -1, false), before) or #assets() ~= 1 then
  fail("a missing clipboard tool changed the buffer or assets/")
end
for _, tool in ipairs({ "wl-paste", "xclip", "pngpaste", "powershell.exe" }) do
  if not (warnings[1] or ""):find(tool, 1, true) then
    fail("the warning without a clipboard tool leaves out " .. tool .. ": " .. vim.inspect(warnings))
  end
end
vim.env.PATH = path
say(":Lsg image with no clipboard tool names the tools it looks for and changes nothing")

vim.cmd("qall!")
