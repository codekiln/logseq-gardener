-- The two quick ways to start a task in LazyVim, on a copy of the LSP fixture graph: LazyVim's
-- keymap picker, `<leader>sk`, finds `\t` by "todo" and by "task", and typing `/todo` on a new
-- page's empty bullet lists `TODO` first in blink.cmp's menu and writes `- TODO ` when accepted.
-- Run by `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden_buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = garden_buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end

-- The keymap picker, as `<leader>sk` opens it, with a search typed in.
for _, search in ipairs({ "todo", "task" }) do
  local picker = Snacks.picker.keymaps({ pattern = search })
  vim.wait(500)
  vim.wait(5000, function()
    return not picker:is_active()
  end, 50)
  local found = false
  for _, item in ipairs(picker:items()) do
    local map = item.item or {}
    if map.lhs == "\\t" and map.buffer == garden_buf then
      found = true
    end
  end
  picker:close()
  if not found then
    fail(("LazyVim's keymap picker does not list \\t for the search %q"):format(search))
  end
  say(("LazyVim's keymap picker lists \\t for the search %q"):format(search))
end

-- `/todo` typed one character at a time on the empty bullet of a new page.
local menu = require("blink.cmp.completion.list")
vim.cmd.edit(vim.fn.fnameescape(vim.fn.getcwd() .. "/pages/Task scratch.md"))
local buf = vim.api.nvim_get_current_buf()

local function check()
  local first = menu.items and menu.items[1]
  if not first or first.label ~= "TODO" then
    fail("typing /todo listed " .. vim.inspect(first and first.label) .. " first, not TODO")
  end
  require("blink.cmp").accept()
  vim.defer_fn(function()
    vim.cmd.stopinsert()
    local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
    if not vim.deep_equal(lines, { "- TODO " }) then
      fail("accepting TODO after /todo gave " .. vim.inspect(lines))
    end
    say("typing /todo, blink.cmp lists TODO first, and accepting it writes - TODO ")
    vim.cmd("qall!")
  end, 1000)
end

local function start()
  if #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) == 0 then
    return vim.defer_fn(start, 100)
  end
  vim.api.nvim_feedkeys("A", "t", false)
  local chars = vim.split("/todo", "")
  local function type_next(at)
    if at > #chars then
      -- The menu shows the answer to the last keystroke once blink.cmp has drawn it.
      return vim.defer_fn(check, 1500)
    end
    vim.api.nvim_feedkeys(chars[at], "t", false)
    vim.defer_fn(function()
      type_next(at + 1)
    end, 150)
  end
  vim.defer_fn(function()
    type_next(1)
  end, 500)
end

vim.defer_fn(function()
  fail("the task check did not finish within 60 seconds")
end, 60000)
start()
