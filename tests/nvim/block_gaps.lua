-- `<leader>uW` draws an empty line above each Logseq block on the screen, beside closed folds and
-- block embeds, and writes nothing to the file. On a copy of the LSP fixture garden's
-- pages/Recipes.md. Run by `mise run lsp:nvim-check`.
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
local gaps = require("lsg.gaps")
local page = vim.api.nvim_buf_get_lines(buf, 0, -1, false)

local function gap_rows()
  local rows = {}
  for _, mark in ipairs(vim.api.nvim_buf_get_extmarks(buf, gaps.ns, 0, -1, { details = true })) do
    if not mark[4].virt_lines_above then
      fail("a gap at row " .. mark[2] .. " is drawn below its line")
    end
    rows[#rows + 1] = mark[2] + 1
  end
  return rows
end

-- The screen row of a buffer line's first cell, after a redraw.
local function screen_row(lnum)
  vim.cmd("redraw!")
  return vim.fn.screenpos(0, lnum, 1).row
end

local function blank(row)
  local cells = {}
  for col = 1, 40 do
    cells[#cells + 1] = vim.fn.screenstring(row, col)
  end
  return vim.trim(table.concat(cells)) == ""
end

-- Off by default, with its key in the Logseq graph buffer.
if #gap_rows() ~= 0 then
  fail("gaps are drawn with the defaults: " .. vim.inspect(gap_rows()))
end
local map = vim.fn.maparg(vim.keycode("<leader>uW"), "n", false, true)
if map.buffer ~= 1 or map.desc ~= "Logseq Toggle Space Between Blocks" then
  fail("<leader>uW is " .. vim.inspect(map))
end

-- Wait for the embed's lines under line 7, so the gap and the embed draw together.
local embed_ns = require("lsg.embed").ns
if not vim.wait(20000, function()
  return #vim.api.nvim_buf_get_extmarks(buf, embed_ns, 0, -1, {}) > 0
end, 50) then
  fail("the embed on line 7 drew no lines")
end
local embed = vim.api.nvim_buf_get_extmarks(buf, embed_ns, 0, -1, { details = true })[1]
local embed_lines = #embed[4].virt_lines

vim.api.nvim_feedkeys(vim.keycode("<leader>uW"), "mx", false)
if not require("lsg").config.block_gaps then
  fail("<leader>uW did not turn the gaps on")
end
-- Each block but the first, which already has the empty line 2 above it. The property lines 4, 5
-- and 10 start no block.
local want = { 6, 7, 8, 9, 11, 12, 13, 14, 15, 16 }
if not vim.deep_equal(gap_rows(), want) then
  fail("gaps sit above lines " .. vim.inspect(gap_rows()) .. ", expected " .. vim.inspect(want))
end
if screen_row(6) ~= screen_row(5) + 2 or not blank(screen_row(5) + 1) then
  fail("the screen shows no empty row between line 5 and the block on line 6")
end
if screen_row(5) ~= screen_row(4) + 1 then
  fail("the screen shows a gap between the property lines 4 and 5")
end
say("<leader>uW draws an empty row above each block and none between property lines")

-- The embed's lines stay under line 7, and the gap comes after them, above line 8.
if screen_row(8) ~= screen_row(7) + embed_lines + 2 or not blank(screen_row(8) - 1) then
  fail(("line 7 is on row %d and line 8 on row %d, with %d embed lines between"):format(
    screen_row(7), screen_row(8), embed_lines))
end
say("the gap above line 8 comes after the embed's lines under line 7")

-- A closed fold keeps the gap above it, and the blocks it hides draw none. The folds come from the
-- server's folding ranges, which can arrive after the embed's lines, so wait for the fold on line 3.
if not vim.wait(20000, function()
  return vim.fn.foldlevel(3) > 0
end, 50) then
  fail("the server's folding ranges gave line 3 no fold")
end
vim.api.nvim_win_set_cursor(0, { 3, 0 })
vim.cmd("normal! zc")
if vim.fn.foldclosed(3) ~= 3 or vim.fn.foldclosedend(3) ~= 8 then
  fail("zc on line 3 folded lines " .. vim.fn.foldclosed(3) .. " to " .. vim.fn.foldclosedend(3))
end
if screen_row(9) ~= screen_row(3) + 2 or not blank(screen_row(3) + 1) then
  fail(("the closed fold is on row %d and line 9 on row %d"):format(screen_row(3), screen_row(9)))
end
vim.cmd("normal! zo")
say("a closed fold shows one empty row after it, above the next block")

-- A line inside a fenced code block starts no block, and a change to the page moves the gaps.
local fenced = { "- A script", "  ```", "  - not a block", "  ```", "- After the code" }
vim.api.nvim_buf_set_lines(buf, -1, -1, false, fenced)
vim.cmd("doautocmd TextChanged")
local last = #page
if not vim.deep_equal(gap_rows(), vim.list_extend(vim.deepcopy(want), { last + 1, last + 5 })) then
  fail("after the code block, gaps sit above lines " .. vim.inspect(gap_rows()))
end
vim.api.nvim_buf_set_lines(buf, last, -1, false, {})
vim.cmd("doautocmd TextChanged")
say("a line inside a fenced code block gets no gap, and the gaps follow a change to the page")

-- Off again, and the file never held the gaps.
vim.api.nvim_feedkeys(vim.keycode("<leader>uW"), "mx", false)
if #gap_rows() ~= 0 or require("lsg").config.block_gaps then
  fail("a second <leader>uW left gaps above lines " .. vim.inspect(gap_rows()))
end
if not vim.deep_equal(vim.api.nvim_buf_get_lines(buf, 0, -1, false), page) then
  fail("the gaps changed the page's lines")
end
say("a second <leader>uW removes the gaps, and the page's lines never changed")
vim.cmd("qall!")
