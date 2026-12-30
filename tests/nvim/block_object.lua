-- The `iO` and `aO` text objects for the Logseq block under the cursor, on a scratch page of a copy
-- of the LSP fixture garden. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

vim.cmd.edit("pages/Block scratch.md")
local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return vim.fn.maparg("aO", "o", false, true).buffer == 1
end, 50) then
  fail("aO is not mapped in operator-pending mode in a Logseq graph buffer")
end
for _, lhs in ipairs({ "iO", "aO" }) do
  if vim.fn.maparg(lhs, "x") == "" then
    fail(lhs .. " has no visual-mode key")
  end
end

local function lines()
  return vim.api.nvim_buf_get_lines(buf, 0, -1, false)
end

local function expect(want, what)
  if not vim.deep_equal(lines(), want) then
    fail(what .. " left\n" .. table.concat(lines(), "\n") .. "\nexpected\n" .. table.concat(want, "\n"))
  end
end

-- Run what is already scheduled, such as the change `diO` schedules once as it deletes:
-- Neovim runs scheduled callbacks in order, so the marker scheduled last runs after them.
local function settle()
  local done = false
  vim.schedule(function()
    done = true
  end)
  if not vim.wait(20000, function()
    return done
  end, 10) then
    fail("Neovim never ran what was scheduled")
  end
end

local function run(content, row, keys)
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, content)
  vim.api.nvim_win_set_cursor(0, { row, 0 })
  vim.fn.setreg('"', "")
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
  settle()
end

local page = {
  "title:: Block scratch",
  "",
  "- Fruit",
  "\t- Apple",
  "\t  id:: 66f1a2b0-0000-4000-8000-000000000001",
  "\t\t- Cox",
  "\t\t\t- Orange Pippin",
  "\t\t- Gala",
  "\t- Pear",
  "- Vegetables",
}

-- `yaO` copies the block with its children, linewise, from any of its lines.
run(page, 5, "yaO")
if vim.fn.getreg('"') ~= table.concat({ page[4], page[5], page[6], page[7], page[8] }, "\n") .. "\n" then
  fail("yaO on the id:: line of - Apple copied " .. vim.inspect(vim.fn.getreg('"')))
end
if vim.fn.getregtype('"') ~= "V" then
  fail("yaO copied " .. vim.fn.getregtype('"') .. " text, not lines")
end
say("yaO on the id:: line of - Apple copies its lines and its children's lines")

-- `yiO` copies the block alone: its first line and its property lines.
run(page, 4, "yiO")
if vim.fn.getreg('"') ~= page[4] .. "\n" .. page[5] .. "\n" then
  fail("yiO on - Apple copied " .. vim.inspect(vim.fn.getreg('"')))
end
say("yiO on - Apple copies its first line and its id:: line")

-- `daO` deletes the block with its children, and the blocks around it keep their levels.
run(page, 4, "daO")
expect({ "title:: Block scratch", "", "- Fruit", "\t- Pear", "- Vegetables" }, "daO on - Apple")
say("daO on - Apple deletes it with its children")

-- A count takes the blocks after it at the same level too, and stops at the parent's end.
run(page, 4, "3daO")
expect({ "title:: Block scratch", "", "- Fruit", "- Vegetables" }, "3daO on - Apple")
say("3daO on - Apple deletes - Apple and - Pear and stops at the end of - Fruit")

-- `diO` deletes the block alone, and its children take its place one level up.
run(page, 4, "diO")
expect({
  "title:: Block scratch",
  "",
  "- Fruit",
  "\t- Cox",
  "\t\t- Orange Pippin",
  "\t- Gala",
  "\t- Pear",
  "- Vegetables",
}, "diO on - Apple")
-- One `u` brings back the block and its children's indent.
vim.cmd("normal! u")
expect(page, "u after diO on - Apple")
say("diO on - Apple moves its children up into its place, and u undoes both")

-- `.` repeats `diO`.
run(page, 4, "diO")
vim.api.nvim_win_set_cursor(0, { 4, 0 })
vim.api.nvim_feedkeys(".", "mtx", false)
settle()
expect({
  "title:: Block scratch",
  "",
  "- Fruit",
  "\t- Orange Pippin",
  "\t- Gala",
  "\t- Pear",
  "- Vegetables",
}, ". after diO")
say(". repeats diO on - Cox")

-- `vaO` selects the block with its children linewise, and `>` indents them all.
run(page, 9, "vaO")
local mode = vim.api.nvim_get_mode().mode
local top, bottom = vim.fn.line("v"), vim.fn.line(".")
vim.cmd("normal! \27")
if mode ~= "V" or top ~= 9 or bottom ~= 9 then
  fail(("vaO on - Pear selected lines %d to %d in mode %s"):format(top, bottom, mode))
end
run(page, 3, "vaO")
top, bottom = vim.fn.line("v"), vim.fn.line(".")
vim.cmd("normal! \27")
if top ~= 3 or bottom ~= 9 then
  fail(("vaO on - Fruit selected lines %d to %d"):format(top, bottom))
end
say("vaO selects a block with its children linewise")

-- `ciO` replaces the block's own lines and leaves its children under the new text.
run(page, 4, "ciO- Quince<Esc>")
expect({
  "title:: Block scratch",
  "",
  "- Fruit",
  "\t- Quince",
  "\t\t- Cox",
  "\t\t\t- Orange Pippin",
  "\t\t- Gala",
  "\t- Pear",
  "- Vegetables",
}, "ciO on - Apple")
say("ciO on - Apple replaces its lines and keeps its children")

-- Above the first block there is no block, and nothing is deleted.
run(page, 1, "daO")
expect(page, "daO on the page's property line")
say("daO above the first block deletes nothing")

vim.cmd("qall!")
