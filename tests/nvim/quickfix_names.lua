-- Page names in the quickfix list, with the plugin's defaults and no snacks.nvim, on a copy of the
-- LSP fixture garden: each entry in a garden page starts with the page's name, a journal's with
-- its title, an entry outside the garden keeps its path, and `<leader>uR` turns the names off and
-- on. Run by `mise run lsp:nvim-check`.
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
if vim.o.quickfixtextfunc ~= require("lsg.picker").quickfix_expr then
  fail(("'quickfixtextfunc' is %q"):format(vim.o.quickfixtextfunc))
end
-- The titles arrive from the server after the client attaches.
if not vim.wait(20000, function()
  return require("lsg.picker").title(vim.fn.fnamemodify("pages/Fruit___Apple.md", ":p")) ~= nil
end, 50) then
  fail("the plugin has no page titles")
end

local outside = vim.fn.fnamemodify("../outside-notes.md", ":p")
vim.fn.writefile({ "- notes" }, outside)
local function list()
  vim.fn.setqflist({}, " ", {
    title = "Check",
    items = {
      { filename = "pages/Fruit___Apple.md", lnum = 1, col = 3, type = "E", text = "An apple\n  is crisp" },
      { filename = "journals/2026_01_02.md", lnum = 4, col = 0, text = "TODO buy more" },
      { filename = outside, lnum = 1, col = 1, text = "notes" },
    },
  })
  vim.cmd("copen")
  local lines = vim.api.nvim_buf_get_lines(0, 0, -1, false)
  vim.cmd("cclose")
  return lines
end

local lines = list()
local want = { "Fruit/Apple|1 col 3 error| An apple is crisp", "Jan 2nd, 2026|4| TODO buy more" }
for i, line in ipairs(want) do
  if lines[i] ~= line then
    fail(("quickfix line %d reads %q, expected %q"):format(i, tostring(lines[i]), line))
  end
end
if not lines[3]:find("outside-notes.md", 1, true) then
  fail(("an entry outside the garden reads %q"):format(lines[3]))
end
say("the quickfix list shows page names:\n" .. table.concat(lines, "\n"))

-- With no `mapleader`, `<leader>` is `\`.
vim.api.nvim_feedkeys("\\uR", "x", false)
if require("lsg").config.picker_names then
  fail("<leader>uR left page names on")
end
lines = list()
if not lines[1]:find("Fruit___Apple.md", 1, true) then
  fail(("with page names off, quickfix line 1 reads %q"):format(lines[1]))
end
say("<leader>uR turns page names off: " .. lines[1])

vim.cmd("qa!")
