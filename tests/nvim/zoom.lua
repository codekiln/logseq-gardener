-- `\z` zooms the window into the block under the cursor and `\Z` zooms out again, on a copy of
-- the LSP fixture garden's pages/Recipes.md. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function type_keys(keys)
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

local function lines()
  return vim.api.nvim_buf_get_lines(0, 0, -1, false)
end

-- Each fold as `first-last`, for the closed folds the window shows from the top.
local function closed_folds()
  local found, lnum = {}, 1
  while lnum <= vim.api.nvim_buf_line_count(0) do
    local first = vim.fn.foldclosed(lnum)
    if first ~= -1 then
      local last = vim.fn.foldclosedend(lnum)
      found[#found + 1] = first .. "-" .. last
      lnum = last + 1
    else
      lnum = lnum + 1
    end
  end
  return table.concat(found, " ")
end

local function expect_folds(want, what)
  local got = closed_folds()
  if got ~= want then
    fail(what .. ": the closed folds are '" .. got .. "', expected '" .. want .. "'")
  end
end

if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached to pages/Recipes.md")
end
if not vim.wait(20000, function()
  return vim.fn.foldlevel(4) > 0
end, 50) then
  fail("the server gave pages/Recipes.md no folds")
end
for _, key in ipairs({ "\\z", "\\Z" }) do
  if vim.fn.maparg(key, "n", false, true).buffer ~= 1 then
    fail(key .. " is not mapped in a Logseq graph buffer")
  end
end
local page = vim.deepcopy(lines())

-- Recipes.md: the page's properties on lines 1-2, - Apple cake on 3-8 with - Peel four on 6-7,
-- - Pear tart on 9-12, and - Ideas on 13-16.
vim.api.nvim_win_set_cursor(0, { 6, 0 })
type_keys("\\z")
expect_folds("1-5 8-16", "\\z on - Peel four")
local crumb = vim.fn.foldtextresult(1)
if not crumb:find("Recipes › Apple cake", 1, true) then
  fail("the fold above - Peel four shows '" .. crumb .. "', not the page and the parent block")
end
if vim.api.nvim_win_get_cursor(0)[1] ~= 6 then
  fail("\\z moved the cursor off - Peel four")
end
io.stdout:write("\\z on - Peel four shows only that block, below a fold that reads " .. crumb .. "\n")

-- `\Z` zooms out to the parent, - Apple cake, and the block below it stays hidden.
type_keys("\\Z")
expect_folds("1-2 9-16", "\\Z from - Peel four")
io.stdout:write("\\Z zooms out to - Apple cake\n")

-- `zc` inside the zoom writes `collapsed:: true` only on the block it folds. The fold of the
-- lines below the zoom starts on - Pear tart, a block with children, and writes nothing.
vim.api.nvim_win_set_cursor(0, { 6, 0 })
type_keys("zc")
local want = vim.deepcopy(page)
table.insert(want, 7, "\t  collapsed:: true")
if not vim.deep_equal(lines(), want) then
  fail("zc inside the zoom left\n" .. table.concat(lines(), "\n"))
end
type_keys("zo")
if not vim.deep_equal(lines(), page) then
  fail("zo inside the zoom left\n" .. table.concat(lines(), "\n"))
end
-- `zR` opens every fold in the zoom and keeps the lines outside it hidden.
type_keys("zR")
expect_folds("1-2 9-16", "zR inside the zoom")
if not vim.deep_equal(lines(), page) then
  fail("zR inside the zoom left\n" .. table.concat(lines(), "\n"))
end
io.stdout:write("zc, zo and zR in a zoom write collapsed:: only on the block they fold, and keep the zoom\n")

-- `\Z` from a top-level block shows the whole page, and the zoom wrote nothing to it.
type_keys("\\Z")
expect_folds("", "\\Z from - Apple cake")
if vim.wo.foldexpr ~= "v:lua.vim.lsp.foldexpr()" then
  fail("after zooming out the window's foldexpr is " .. vim.wo.foldexpr)
end
if not vim.deep_equal(lines(), page) then
  fail("zooming in and out changed the page")
end
io.stdout:write("\\Z from a top-level block shows the whole page and leaves the page unchanged\n")

-- `:Lsg zoom` zooms into the block of a property line. Logseq shows the children of a zoomed
-- block that writes `collapsed:: true`, and a fold key on it leaves the line alone.
vim.api.nvim_buf_set_lines(0, 9, 9, false, { "  collapsed:: true" })
vim.wait(1000)
vim.api.nvim_win_set_cursor(0, { 10, 0 })
vim.cmd("Lsg zoom")
expect_folds("1-8 14-17", "Lsg zoom on - Pear tart's properties")
local collapsed = vim.deepcopy(lines())
vim.api.nvim_win_set_cursor(0, { 9, 0 })
type_keys("zc")
type_keys("zo")
if not vim.deep_equal(lines(), collapsed) then
  fail("zc and zo on the zoomed - Pear tart left\n" .. table.concat(lines(), "\n"))
end
vim.cmd("Lsg zoom out")
expect_folds("9-13", "Lsg zoom out from - Pear tart")
io.stdout:write(":Lsg zoom shows a collapsed block's children, and folds it again on zooming out\n")
vim.cmd("qall!")
