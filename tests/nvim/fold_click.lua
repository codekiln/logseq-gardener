-- A click in the fold column writes `collapsed:: true` to the page and removes it, on a copy of the
-- LSP fixture garden's pages/Recipes.md, both in Neovim's own fold column and in a status column
-- whose click handler toggles the fold, as LazyVim's does. A click in the text writes nothing, and
-- a click on a fold outside a zoom leaves it closed.
-- Run by `mise run lsp:nvim-check`.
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

-- Neovim reads the mouse events from its input queue only between steps of its main loop, so the
-- check runs in a coroutine and gives way to the loop after each click.
local function pause(ms)
  local co = coroutine.running()
  vim.defer_fn(function()
    coroutine.resume(co)
  end, ms)
  coroutine.yield()
end

local page = vim.deepcopy(lines())
local function expect(after, what)
  local want = {}
  for i, line in ipairs(page) do
    want[#want + 1] = line
    if after[i] then
      want[#want + 1] = after[i] .. "  collapsed:: true"
    end
  end
  if not vim.deep_equal(lines(), want) then
    fail(what .. " left\n" .. table.concat(lines(), "\n") .. "\nexpected\n" .. table.concat(want, "\n"))
  end
end

-- Click at window column `col` (0-based) on the screen row of buffer line `lnum`.
local function click(lnum, col)
  local row = vim.fn.screenpos(0, lnum, 1).row - 1
  vim.api.nvim_input_mouse("left", "press", "", 0, row, col)
  pause(50)
  vim.api.nvim_input_mouse("left", "release", "", 0, row, col)
  pause(200)
end

-- The status column's click handler, as LazyVim's `Snacks.statuscolumn.click_fold` does it.
function _G.lsg_test_click_fold()
  local pos = vim.fn.getmousepos()
  vim.api.nvim_win_set_cursor(pos.winid, { pos.line, 1 })
  vim.api.nvim_win_call(pos.winid, function()
    if vim.fn.foldlevel(pos.line) > 0 then
      vim.cmd("normal! za")
    end
  end)
end

local function check()
  if
    not vim.wait(20000, function()
      return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
    end, 50)
  then
    fail("no logseq_gardener client attached to pages/Recipes.md")
  end
  if not vim.wait(20000, function()
    return vim.fn.foldlevel(4) > 0
  end, 50) then
    fail("the server gave pages/Recipes.md no folds")
  end
  vim.o.mouse = "a"

  -- Neovim's own fold column.
  vim.wo.foldcolumn = "1"
  vim.wo.statuscolumn = ""
  click(3, 0)
  if vim.fn.foldclosed(3) ~= 3 then
    fail("a click in the fold column at - Apple cake left its fold open")
  end
  expect({ [5] = "" }, "a click in the fold column at - Apple cake")
  vim.wait(1000)
  click(3, 0)
  if vim.fn.foldclosed(3) ~= -1 then
    fail("a second click in the fold column at - Apple cake left its fold closed")
  end
  expect({}, "a second click in the fold column at - Apple cake")
  say("a click in the fold column writes collapsed:: true, and a second click removes it")
  vim.wait(1000)

  -- A fold that a search opened keeps `collapsed:: true` when a click toggles another fold.
  click(3, 0)
  expect({ [5] = "" }, "a click at - Apple cake before the search")
  vim.wait(1000)
  vim.api.nvim_win_set_cursor(0, { 1, 0 })
  vim.api.nvim_feedkeys(vim.keycode("/Malus<CR>"), "mtx", false)
  if vim.fn.foldclosed(3) ~= -1 then
    fail("the search for Malus did not open the fold at - Apple cake")
  end
  click(10, 0)
  expect({ [5] = "", [10] = "" }, "a click at - Pear tart after the search")
  vim.wait(1000)
  click(10, 0)
  expect({ [5] = "" }, "a second click at - Pear tart after the search")
  vim.wait(1000)
  -- The fold is open, so a click closes it and a second click, after a pause that keeps the two
  -- from making a double click, opens it and removes the line.
  click(3, 0)
  vim.wait(1000)
  click(3, 0)
  expect({}, "two clicks at - Apple cake after the search")
  say("a click on one fold leaves collapsed:: true on a fold a search opened")
  vim.wait(1000)

  -- A status column whose click handler toggles the fold, as LazyVim's does.
  vim.wo.foldcolumn = "0"
  vim.wo.statuscolumn = "%@v:lua.lsg_test_click_fold@%l %T"
  click(3, 0)
  if vim.fn.foldclosed(3) ~= 3 then
    fail("a click in the status column at - Apple cake left its fold open")
  end
  expect({ [5] = "" }, "a click in the status column at - Apple cake")
  vim.wait(1000)
  click(3, 0)
  expect({}, "a second click in the status column at - Apple cake")
  say("a click in a status column that toggles folds writes and removes collapsed:: true")
  vim.wait(1000)

  -- In a zoom, a click on the fold below the zoomed block opens it, and the zoom closes it again
  -- and writes nothing, as after a fold key.
  vim.api.nvim_win_set_cursor(0, { 6, 0 })
  vim.cmd("Lsg zoom")
  if vim.fn.foldclosed(8) ~= 8 then
    fail(":Lsg zoom on - Peel four left the lines below it open")
  end
  click(8, 0)
  if vim.fn.foldclosed(8) ~= 8 then
    fail("a click on the fold below a zoomed block left it open")
  end
  expect({}, "a click on the fold below a zoomed block")
  vim.cmd("Lsg zoom out")
  vim.cmd("Lsg zoom out")
  say("a click on a fold outside a zoom leaves it closed and writes nothing")
  vim.wait(1000)

  -- A click in the text only places the cursor, even when a fold disagrees with the page.
  vim.api.nvim_win_set_cursor(0, { 3, 0 })
  vim.cmd("normal! zc")
  local textoff = vim.fn.getwininfo(vim.api.nvim_get_current_win())[1].textoff
  click(9, textoff + 4)
  if vim.fn.foldclosed(3) ~= 3 or vim.api.nvim_win_get_cursor(0)[1] ~= 9 then
    fail("a click on the text of - Pear tart did not just place the cursor")
  end
  expect({}, "a click in the text")
  say("a click in the text writes nothing")
  vim.cmd("qall!")
end

coroutine.wrap(function()
  local ok, err = pcall(check)
  if not ok then
    fail(tostring(err))
  end
end)()
