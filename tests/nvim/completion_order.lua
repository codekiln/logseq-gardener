-- The order of completion items in LazyVim's blink.cmp menu, on a copy of the LSP fixture graph
-- with the pages `mise/Task/File`, whose alias is `mise File Tasks`, and
-- `mise/Q/If I place an executable file task in ~/.config/mise`. For each case the check types
-- the text one character at a time into a new page, as a person does, and reads the menu.
-- blink.cmp filters and sorts the server's items again, so the menu keeps the server's order
-- only when every item ties on blink.cmp's own score. Run by `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

-- Each case: the text typed, and the label the menu must list first, when it is known.
local cases = {
  -- Logseq's `[[` menu puts names that start with the typed text first, shortest first.
  { typed = "- [[mise file task", first = "mise File Tasks" },
  { typed = "- #[[mise file task", first = "mise File Tasks" },
  { typed = "tags:: [[mise file task", first = "mise File Tasks" },
  { typed = "- ((executable file task" },
}

local menu = require("blink.cmp.completion.list")

-- The labels in the menu's order, and whether their server ranks, the sortText, rise.
local function read_menu()
  local labels, ranks, rising = {}, {}, true
  for at, item in ipairs(menu.items or {}) do
    if item.source_id == "lsp" then
      labels[#labels + 1] = item.label
      ranks[#ranks + 1] = item.sortText
      if at > 1 and ranks[#ranks - 1] and item.sortText and item.sortText < ranks[#ranks - 1] then
        rising = false
      end
    end
  end
  return labels, ranks, rising
end

local run_case

local function check(case, index)
  local labels, ranks, rising = read_menu()
  local line = vim.api.nvim_get_current_line()
  if #labels < 2 then
    fail(("typing %q listed %s, too few items to show an order"):format(case.typed, vim.inspect(labels)))
  end
  if not rising then
    fail(("typing %q listed the items out of the server's order: %s with ranks %s"):format(
      case.typed,
      vim.inspect(labels),
      vim.inspect(ranks)
    ))
  end
  if case.first and labels[1] ~= case.first then
    fail(("typing %q gave the line %q and listed %s first, not %s: %s"):format(
      case.typed,
      line,
      labels[1],
      case.first,
      vim.inspect(labels)
    ))
  end
  say(("typing %q, blink.cmp lists %s first, in the server's order"):format(case.typed, labels[1]))
  vim.cmd.stopinsert()
  vim.defer_fn(function()
    vim.cmd("bwipeout!")
    run_case(index + 1)
  end, 300)
end

run_case = function(index)
  local case = cases[index]
  if not case then
    vim.cmd("qall!")
    return
  end
  vim.cmd.edit(vim.fn.fnameescape(vim.fn.getcwd() .. "/pages/Order scratch " .. index .. ".md"))
  local buf = vim.api.nvim_get_current_buf()
  local function start()
    if #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) == 0 then
      return vim.defer_fn(start, 100)
    end
    vim.api.nvim_feedkeys("i", "t", false)
    local chars = vim.split(case.typed, "")
    local function type_next(at)
      if at > #chars then
        -- The menu shows the answer to the last keystroke once blink.cmp has drawn it.
        return vim.defer_fn(function()
          check(case, index)
        end, 1500)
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
  start()
end

vim.defer_fn(function()
  fail("the completion order check did not finish within 120 seconds")
end, 120000)
run_case(1)
