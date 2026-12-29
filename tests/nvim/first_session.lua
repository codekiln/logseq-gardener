-- The first minutes in a new page of a Logseq graph, in LazyVim on a copy of the LSP fixture graph:
-- a new journal and a new page open holding one empty bullet, typing on it makes a block, Enter
-- starts the next one, and blink.cmp's Snippets source stays out of the graph. Run by
-- `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local function lines()
  return vim.api.nvim_buf_get_lines(0, 0, -1, false)
end

local function expect(want, what)
  if not vim.wait(5000, function()
    return vim.deep_equal(lines(), want)
  end, 50) then
    fail(what .. ": the buffer holds " .. vim.inspect(lines()) .. ", expected " .. vim.inspect(want))
  end
end

local garden_buf = vim.api.nvim_get_current_buf()
if not vim.wait(60000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = garden_buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
local garden = vim.fn.getcwd()
local today = os.date("%Y_%m_%d")

-- Today's journal has no file, and the fixture's config names no template.
vim.cmd("Lsg journal today")
if not vim.wait(10000, function()
  return vim.api.nvim_buf_get_name(0) == garden .. "/journals/" .. today .. ".md"
end, 50) then
  fail(":Lsg journal today showed " .. vim.api.nvim_buf_get_name(0))
end
expect({ "-" }, ":Lsg journal today")
if vim.uv.fs_stat(garden .. "/journals/" .. today .. ".md") then
  fail(":Lsg journal today wrote a file")
end
-- Opening the day leaves the buffer unmodified, so `:wall` writes no file until you type, as in Logseq.
if vim.bo.modified then
  fail(":Lsg journal today left the buffer modified")
end
vim.cmd("silent wall")
if vim.uv.fs_stat(garden .. "/journals/" .. today .. ".md") then
  fail(":wall after :Lsg journal today wrote a file")
end
say(":Lsg journal today opened journals/" .. today .. ".md holding -, with no file on disk")

-- `A` and the text make a block, and Enter starts the next one.
vim.api.nvim_feedkeys("ACapture a thought\rNest it\27", "x", false)
expect({ "- Capture a thought", "- Nest it" }, "typing on the empty bullet")
if not vim.bo.modified then
  fail("typing on the empty bullet left the buffer unmodified")
end
say("A, a line of text and Enter gave the blocks - Capture a thought and - Nest it")

-- A second `-` after a lone `-` stays as typed.
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "-" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
vim.api.nvim_feedkeys("A--\27", "x", false)
expect({ "---" }, "typing -- after a lone -")
say("typing -- after a lone - gave ---")

-- `p` and `P` on the lone `-` that Escape leaves after `o` put the text after a space, in one undo
-- step, and `.` does the same on the next empty block.
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- First" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
vim.fn.setreg("a", "((abc))", "v")
vim.api.nvim_feedkeys('o\27"ap', "x", false)
expect({ "- First", "- ((abc))" }, '"ap on the lone - after o and Escape')
vim.api.nvim_buf_set_lines(0, 2, 2, false, { "-" })
-- Neovim 0.13's `u` puts the cursor back where it was when the undo step began (`:help news`), so
-- the cursor moves to the lone `-` before the step closes, as a person's separate keys would.
vim.api.nvim_feedkeys("j", "x", false)
-- Setting 'undolevels' closes the undo step, as a key typed by hand would.
vim.o.undolevels = vim.o.undolevels
vim.api.nvim_feedkeys(".", "x", false)
expect({ "- First", "- ((abc))", "- ((abc))" }, ". on the next lone -")
vim.api.nvim_feedkeys("u", "x", false)
expect({ "- First", "- ((abc))", "-" }, "u after . on a lone -")
vim.api.nvim_feedkeys('2"aP', "x", false)
expect({ "- First", "- ((abc))", "- ((abc))((abc))" }, '2"aP on a lone -')
-- Off a lone `-`, and with a register of whole lines, `p` does what Neovim's `p` does.
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- a", "-" })
vim.api.nvim_win_set_cursor(0, { 1, 2 })
vim.api.nvim_feedkeys('"ap', "x", false)
vim.fn.setreg("b", "- c\n", "V")
vim.api.nvim_win_set_cursor(0, { 2, 0 })
vim.api.nvim_feedkeys('"bp', "x", false)
expect({ "- a((abc))", "-", "- c" }, "p off a lone - and with a linewise register")
say("p and P on a lone - put the text after a space, and . repeats it")

-- `gd` on a link to a page with no file opens a buffer holding one empty bullet.
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- See [[Weekend Plan]]" })
vim.api.nvim_win_set_cursor(0, { 1, 12 })
vim.wait(1000)
vim.lsp.buf.definition()
if not vim.wait(10000, function()
  return vim.api.nvim_buf_get_name(0) == garden .. "/pages/Weekend Plan.md"
end, 50) then
  fail("gd on [[Weekend Plan]] showed " .. vim.api.nvim_buf_get_name(0))
end
expect({ "-" }, "gd on a link to a page with no file")
say("gd on [[Weekend Plan]] opened pages/Weekend Plan.md holding -")

-- A page with text opens unchanged, and a lone bullet in a buffer you leave is left as it is.
vim.cmd.edit(garden .. "/pages/Recipes.md")
if #lines() < 2 or lines()[1] == "-" then
  fail("pages/Recipes.md holds " .. vim.inspect(lines()))
end
say("pages/Recipes.md opened with its own text")

-- blink.cmp's Snippets source is off in the graph and on elsewhere.
local snippets = require("blink.cmp.config").sources.providers.snippets
if type(snippets.enabled) ~= "function" or snippets.enabled() ~= false then
  fail("blink.cmp's Snippets source is on in a Logseq graph buffer")
end
say("blink.cmp's Snippets source is off in a Logseq graph buffer")
vim.cmd.edit(garden .. "/logseq/config.edn")
if snippets.enabled() ~= true then
  fail("blink.cmp's Snippets source is off in logseq/config.edn")
end
say("blink.cmp's Snippets source is on in a file of another type in the graph")
local outside = vim.fn.tempname() .. ".md"
vim.fn.writefile({ "# Notes" }, outside)
vim.cmd.edit(outside)
if snippets.enabled() ~= true then
  fail("blink.cmp's Snippets source is off outside a Logseq graph")
end
say("blink.cmp's Snippets source is on in a Markdown file outside a Logseq graph")
vim.cmd("qall!")
