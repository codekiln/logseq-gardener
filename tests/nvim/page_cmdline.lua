-- The page names LazyVim's blink.cmp menu offers after `:Lsg page `, on a copy of the LSP fixture
-- graph with more than 100 pages under `Person/` whose names sort before `Person/Tiago Forte`.
-- For each case the check types the text one character at a time on the command line, as a
-- person does, and reads the menu. blink.cmp's own command-line source asks only for the text
-- before the word under the cursor, so without lsg's help the menu would filter the first 100
-- names under `Person/` and miss `Person/Tiago Forte`. The check also reads the menu after
-- `:Lsg cards `. Run by `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

-- Each case: the keys that start the command line, the text typed after them, and the name the
-- menu must list first.
local cases = {
  { start = ":Lsg page ", typed = "Person/Tiago", first = "Person/Tiago Forte" },
  { start = "\\p", typed = "Person/Tiago", first = "Person/Tiago Forte" },
  -- `:Lsg page` with no name starts `:Lsg page ` on the command line, as `\p` does.
  { start = ":Lsg page<CR>", typed = "Person/Tiago", first = "Person/Tiago Forte" },
  { start = ":Lsg page ", typed = "Tiago", first = "Person/Tiago Forte" },
  -- A name typed in another letter case, and a name with a space in it.
  { start = ":Lsg page ", typed = "person/tiago f", first = "Person/Tiago Forte", accept = true },
  -- `:Lsg cards ` lists the decks in the server's order, each deck before `All`, so the first
  -- `Tab` picks a deck (#1533).
  { start = ":Lsg cards ", typed = "", first = "[[vim]]" },
  -- Other command lines keep blink.cmp's own completion.
  { start = ":Lsg pa", typed = "", first = "page" },
}

local menu = require("blink.cmp.completion.list")

local run_case

local function check(case, index)
  local labels = {}
  for _, item in ipairs(menu.items or {}) do
    labels[#labels + 1] = item.label
  end
  local line = vim.fn.getcmdline()
  if labels[1] ~= case.first then
    fail(("typing %q after %q gave the command line %q and listed %s first, not %s: %s"):format(
      case.typed,
      case.start,
      line,
      tostring(labels[1]),
      case.first,
      vim.inspect(vim.list_slice(labels, 1, 10))
    ))
  end
  say(("typing %q after %q, blink.cmp lists %s first"):format(case.typed, case.start, labels[1]))
  if case.accept then
    require("blink.cmp").select_and_accept()
  end
  vim.defer_fn(function()
    if case.accept then
      line = vim.fn.getcmdline()
      if line ~= "Lsg page " .. case.first then
        fail(("accepting %s left the command line %q"):format(case.first, line))
      end
      say(("accepting %s gives the command line %q"):format(case.first, line))
    end
    vim.api.nvim_feedkeys(vim.keycode("<C-c>"), "nt", false)
    vim.defer_fn(function()
      run_case(index + 1)
    end, 300)
  end, 500)
end

run_case = function(index)
  local case = cases[index]
  if not case then
    vim.cmd("qall!")
    return
  end
  vim.api.nvim_feedkeys(vim.keycode(case.start), "mt", false)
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

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(60000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached in LazyVim")
end
-- The plugin maps `\p` when the client attaches, and attaching can finish after
-- `vim.lsp.get_clients()` already lists the client, so wait for the mapping too.
vim.wait(10000, function()
  return vim.fn.maparg("\\p", "n", false, true).buffer == 1
end, 50)

vim.defer_fn(function()
  fail("the :Lsg page menu check did not finish within 120 seconds")
end, 120000)
run_case(1)
