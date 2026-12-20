-- `:Lsg image` and `\i` with a stand-in `wl-paste` on a copy of the LSP fixture garden, which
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

-- A stand-in for wl-paste that answers from $LSG_CLIPBOARD: `image` offers PNG bytes, `text`
-- offers only text.
local bin = vim.fn.tempname()
vim.fn.mkdir(bin, "p")
local png = "\137PNG\r\n\26\n" .. "stand-in image bytes\0\1\2"
local png_file = bin .. "/image.png"
local file = assert(io.open(png_file, "wb"))
file:write(png)
file:close()
vim.fn.writefile({
  "#!/bin/sh",
  'if [ "$1" = --list-types ]; then',
  '  if [ "$LSG_CLIPBOARD" = image ]; then printf "image/png\\ntext/plain\\n"; else printf "text/plain\\n"; fi',
  "  exit 0",
  "fi",
  'if [ "$1" = --type ] && [ "$2" = image/png ] && [ "$LSG_CLIPBOARD" = image ]; then',
  '  cat "' .. png_file .. '"',
  "  exit 0",
  "fi",
  'echo "No suitable type of content copied" >&2',
  "exit 1",
}, bin .. "/wl-paste")
vim.fn.setfperm(bin .. "/wl-paste", "rwxr-xr-x")
vim.env.PATH = bin .. ":" .. vim.env.PATH
vim.env.WAYLAND_DISPLAY = "wayland-stand-in"
vim.env.DISPLAY = nil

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
vim.env.LSG_CLIPBOARD = "image"
if vim.fn.maparg("\\i", "n", false, true).desc ~= "Paste clipboard image" then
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
say("\\i saves the clipboard's image as assets/" .. name .. " and puts ![image.png](../assets/" .. name .. ") after the cursor, undone in one step")

-- Text on the clipboard.
local before = vim.api.nvim_buf_get_lines(journal, 0, -1, false)
vim.env.LSG_CLIPBOARD = "text"
warnings = {}
vim.cmd("Lsg image")
vim.wait(500)
if not vim.deep_equal(vim.api.nvim_buf_get_lines(journal, 0, -1, false), before) or #assets() ~= 1 then
  fail("text on the clipboard changed the buffer or assets/")
end
if not (warnings[1] or ""):find("holds no image", 1, true) then
  fail("text on the clipboard warned " .. vim.inspect(warnings))
end
say(":Lsg image with text on the clipboard warns and changes nothing")

-- No clipboard tool.
vim.env.WAYLAND_DISPLAY = nil
vim.env.LSG_CLIPBOARD = "image"
warnings = {}
vim.cmd("Lsg image")
vim.wait(500)
if not vim.deep_equal(vim.api.nvim_buf_get_lines(journal, 0, -1, false), before) or #assets() ~= 1 then
  fail("a missing clipboard tool changed the buffer or assets/")
end
for _, tool in ipairs({ "wl-paste", "xclip", "pngpaste", "powershell.exe" }) do
  if not (warnings[1] or ""):find(tool, 1, true) then
    fail("the warning without a clipboard tool leaves out " .. tool .. ": " .. vim.inspect(warnings))
  end
end
say(":Lsg image with no clipboard tool names the tools it looks for and changes nothing")

vim.cmd("qall!")
