-- `<leader>uO` turns on document mode, which hides each block's `- ` bullet on the screen, as
-- Logseq's `t d` does, except on the cursor's line and a closed fold, and writes nothing to the
-- file. On a copy of the LSP fixture garden's pages/Recipes.md. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached to pages/Recipes.md")
end
vim.o.columns = 120
vim.o.lines = 60
vim.wo.conceallevel = 2
vim.wo.list = false
local document = require("lsg.document")
local page = vim.api.nvim_buf_get_lines(buf, 0, -1, false)

local function concealed()
  local marks = {}
  for _, mark in ipairs(vim.api.nvim_buf_get_extmarks(buf, document.ns, 0, -1, { details = true })) do
    marks[#marks + 1] = { mark[2] + 1, mark[3], mark[4].end_col }
  end
  return marks
end

-- The text the screen shows for a buffer line, from its first cell, after a redraw.
local function screen_line(lnum)
  vim.cmd("redraw!")
  local pos = vim.fn.screenpos(0, lnum, 1)
  local cells = {}
  for col = 1, 40 do
    cells[#cells + 1] = vim.fn.screenstring(pos.row, col)
  end
  return vim.trim(table.concat(cells))
end

-- Off by default, with its key in the Logseq graph buffer.
if #concealed() ~= 0 then
  fail("bullets are hidden with the defaults: " .. vim.inspect(concealed()))
end
local map = vim.fn.maparg(vim.keycode("<leader>uO"), "n", false, true)
if map.buffer ~= 1 or map.desc ~= "Logseq Toggle Document Mode" then
  fail("<leader>uO is " .. vim.inspect(map))
end

vim.api.nvim_win_set_cursor(0, { 1, 0 })
vim.api.nvim_feedkeys(vim.keycode("<leader>uO"), "mx", false)
if not require("lsg").config.document_mode then
  fail("<leader>uO did not turn document mode on")
end
-- Each block's `- `, at its indent: none on the property lines 1, 4, 5 and 10.
local want = {
  { 3, 0, 2 }, { 6, 1, 3 }, { 7, 2, 4 }, { 8, 1, 3 }, { 9, 0, 2 }, { 11, 1, 3 },
  { 12, 1, 3 }, { 13, 0, 2 }, { 14, 1, 3 }, { 15, 1, 3 }, { 16, 1, 3 },
}
if not vim.deep_equal(concealed(), want) then
  fail("hidden bullets are " .. vim.inspect(concealed()) .. ", expected " .. vim.inspect(want))
end
if not screen_line(3):match("^Apple cake #") or screen_line(9) ~= "Pear tart" then
  fail(("the screen shows line 3 as %q and line 9 as %q"):format(screen_line(3), screen_line(9)))
end
say("<leader>uO hides each block's bullet and leaves the property lines")

-- The cursor's line shows its bullet, as a block in Logseq shows its bullet under the mouse.
vim.api.nvim_win_set_cursor(0, { 9, 0 })
if screen_line(9) ~= "- Pear tart" then
  fail("with the cursor on line 9 the screen shows " .. screen_line(9))
end
say("the cursor's line shows its bullet")

-- A closed fold keeps its bullet, as a collapsed block does in Logseq.
if not vim.wait(20000, function()
  return vim.fn.foldlevel(3) > 0
end, 50) then
  fail("the server gave line 3 no fold")
end
vim.api.nvim_win_set_cursor(0, { 3, 0 })
vim.cmd("normal! zc")
vim.api.nvim_win_set_cursor(0, { 13, 0 })
if vim.fn.foldclosed(3) ~= 3 or not screen_line(3):match("^%- Apple cake") then
  fail("the closed fold on line 3 shows " .. screen_line(3))
end
vim.cmd("normal! zR")
say("a closed fold keeps its bullet")

-- A line inside a fenced code block keeps its `- `, and a change to the page moves the marks.
local fenced = { "- A script", "  ```", "  - not a block", "  ```", "-" }
vim.api.nvim_buf_set_lines(buf, -1, -1, false, fenced)
vim.cmd("doautocmd TextChanged")
local last = #page
local more = vim.list_extend(vim.deepcopy(want), { { last + 1, 0, 2 }, { last + 5, 0, 1 } })
if not vim.deep_equal(concealed(), more) then
  fail("after the code block, hidden bullets are " .. vim.inspect(concealed()))
end
vim.api.nvim_buf_set_lines(buf, last, -1, false, {})
vim.cmd("doautocmd TextChanged")
say("a line inside a fenced code block keeps its dash, an empty block hides its dash, and a change moves the marks")

-- Off again: the bullets come back, and the file never changed.
vim.api.nvim_feedkeys(vim.keycode("<leader>uO"), "mx", false)
if #concealed() ~= 0 or require("lsg").config.document_mode then
  fail("a second <leader>uO left bullets hidden: " .. vim.inspect(concealed()))
end
if not vim.deep_equal(vim.api.nvim_buf_get_lines(buf, 0, -1, false), page) then
  fail("document mode changed the page's lines")
end
say("a second <leader>uO shows the bullets again, and the page's lines never changed")
vim.cmd("qall!")
