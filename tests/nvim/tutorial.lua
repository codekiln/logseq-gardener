-- `:Lsg tutorial` opens the book from a copy of the plugin's documentation graph in Neovim's data
-- folder, leaves the plugin's folder unchanged, and merges a new release into the copy. Run by
-- `mise run lsp:nvim-check` with `XDG_DATA_HOME` in its work folder.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local tutorial = require("lsg.tutorial")
local commands = require("lsg.commands")

local function read(path)
  local file = io.open(path, "rb")
  if not file then
    return nil
  end
  local text = file:read("*a")
  file:close()
  return text
end

local function write(path, text)
  vim.fn.mkdir(vim.fs.dirname(path), "p")
  local file = assert(io.open(path, "wb"))
  file:write(text)
  file:close()
end

local copy = tutorial.copy()
if not vim.startswith(copy, vim.env.XDG_DATA_HOME) then
  fail("the copy is outside the test's data folder: " .. copy)
end
local front = tutorial.book .. ".md"
local source_front = read(tutorial.source() .. "/pages/" .. front)
if not source_front then
  fail("no front page in the plugin's documentation graph at " .. tutorial.source())
end

-- From an empty buffer outside any graph, the front page opens from the copy, and lsg lsp attaches
-- with the copy as its root.
vim.cmd("enew")
vim.cmd("Lsg tutorial")
local opened = vim.api.nvim_buf_get_name(0)
if vim.uv.fs_realpath(opened) ~= vim.uv.fs_realpath(copy .. "/pages/" .. front) then
  fail(":Lsg tutorial opened " .. opened)
end
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached to the book's front page")
end
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 })[1]
if vim.uv.fs_realpath(client.root_dir) ~= vim.uv.fs_realpath(copy) then
  fail("the client's root is " .. tostring(client.root_dir))
end

-- Saving a change to the book writes to the copy, not to the plugin's folder.
vim.api.nvim_buf_set_lines(0, -1, -1, false, { "- A note of my own" })
vim.cmd("silent write")
if read(tutorial.source() .. "/pages/" .. front) ~= source_front then
  fail("saving the book changed the plugin's folder")
end
if not read(copy .. "/pages/" .. front):find("A note of my own", 1, true) then
  fail("saving the book left the copy unchanged")
end

-- Reviewing the book's own deck writes each score into the copy, and the plugin's folder keeps
-- its text, so lazy.nvim can still update the plugin.
local function scores(dir)
  local count = 0
  for name in vim.fs.dir(dir .. "/pages") do
    local text = read(dir .. "/pages/" .. name) or ""
    for _ in text:gmatch("card%-last%-score::") do
      count = count + 1
    end
  end
  return count
end
local shipped_scores = scores(tutorial.source())
local cards = require("lsg.cards")
cards.open("[[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]")
if not vim.wait(20000, function()
  return cards.current ~= nil and cards.current.win ~= nil
end, 50) then
  fail("the review of the book's deck did not open")
end
local function press(keys)
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end
press("s")
press("r")
if not vim.wait(20000, function()
  return scores(copy) > shipped_scores
end, 50) then
  fail("a score of the book's card wrote nothing into the copy")
end
if scores(tutorial.source()) ~= shipped_scores then
  fail("a score of the book's card wrote into the plugin's folder")
end
press("q")
io.stdout:write("lsg tutorial reviewed a card of the book in the copy\n")

-- The command line completes lesson numbers.
local numbers = commands.complete("", "Lsg tutorial ")
if not vim.list_contains(numbers, "01") or not vim.list_contains(numbers, "05") then
  fail(":Lsg tutorial completes " .. vim.inspect(numbers))
end
local after_modifier = vim.fn.getcompletion("vertical Lsg tutorial ", "cmdline")
if not vim.list_contains(after_modifier, "05") then
  fail(":vertical Lsg tutorial completes " .. vim.inspect(after_modifier))
end

-- A modifier opens the lesson in a new window, and the page stays in the first.
vim.cmd("silent only")
-- LazyVim opens a vertical split on the right.
vim.o.splitright = true
vim.cmd("vertical Lsg tutorial 05")
local windows = vim.api.nvim_tabpage_list_wins(0)
if #windows ~= 2 or not vim.api.nvim_buf_get_name(0):find("___05%-") then
  fail(":vertical Lsg tutorial 05 gave " .. #windows .. " windows, showing " .. vim.api.nvim_buf_get_name(0))
end
local left = vim.api.nvim_win_get_buf(vim.fn.win_getid(1))
if vim.api.nvim_buf_get_name(left) ~= opened then
  fail("the first window shows " .. vim.api.nvim_buf_get_name(left))
end
if vim.fn.win_getid() ~= vim.fn.win_getid(2) then
  fail("the lesson is not in the window on the right")
end
io.stdout:write("lsg tutorial opened the book from " .. copy .. " and left the plugin's folder unchanged\n")

-- A new release merges into the copy.
local work = vim.fn.tempname()
local source, mine, release = work .. "/source", work .. "/copy", work .. "/release"
write(source .. "/pages/a.md", "- one\n- two\n- three\n")
write(source .. "/pages/b.md", "- b\n")
write(source .. "/pages/c.md", "- c\n")
write(source .. "/pages/d.md", "- d\n")
write(source .. "/pages/e.md", "- e\n")
-- The reader wrote a journal before any release shipped one for that day.
write(mine .. "/journals/2026_12_22.md", "- my day\n")
tutorial.sync(source, mine, release)
if read(mine .. "/pages/a.md") ~= "- one\n- two\n- three\n" then
  fail("the first sync did not copy a.md")
end
-- The reader adds to a.md and changes d.md; the release changes a.md and b.md and drops c.md and d.md.
write(mine .. "/pages/a.md", "- one\n- two\n- three\n- my line\n")
write(mine .. "/pages/d.md", "- d, my way\n")
-- The reader deleted e.md, which the release still ships unchanged.
os.remove(mine .. "/pages/e.md")
write(source .. "/pages/a.md", "- ONE\n- two\n- three\n")
write(source .. "/pages/b.md", "- b, new\n")
os.remove(source .. "/pages/c.md")
os.remove(source .. "/pages/d.md")
write(source .. "/journals/2026_12_22.md", "- the release's day\n")
local lost = tutorial.sync(source, mine, release)
local function expect(name, want)
  local got = read(mine .. "/pages/" .. name)
  if got ~= want then
    fail(("after the update, %s holds %s, expected %s"):format(name, vim.inspect(got), vim.inspect(want)))
  end
end
expect("a.md", "- ONE\n- two\n- three\n- my line\n")
expect("b.md", "- b, new\n")
expect("c.md", nil)
expect("d.md", "- d, my way\n")
expect("e.md", "- e\n")
local journal = read(mine .. "/journals/2026_12_22.md")
if journal ~= "- my day\n" then
  fail("the release's journal replaced the reader's: " .. vim.inspect(journal))
end
if lost ~= 0 or read(release .. "/pages/c.md") or read(release .. "/pages/a.md") ~= "- ONE\n- two\n- three\n" then
  fail("the release folder does not match the new release")
end
vim.fn.delete(work, "rf")
io.stdout:write("lsg tutorial merged a new release and kept the reader's change\n")
vim.cmd("qall!")
