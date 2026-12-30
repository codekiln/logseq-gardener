-- The fold keys write `collapsed:: true` to the page, on a copy of the LSP fixture garden's
-- pages/Recipes.md. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function lines()
  return vim.api.nvim_buf_get_lines(0, 0, -1, false)
end

local function type_keys(keys)
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

-- The page as it opened, with `collapsed:: true` after the lines in `after`, each at its indent.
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

local attached = vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50)
if not attached then
  fail("no logseq_gardener client attached to pages/Recipes.md")
end
if vim.fn.maparg("zc", "n", false, true).buffer ~= 1 then
  fail("zc is not mapped in a Logseq graph buffer")
end
-- Each fold key has its own description, which leads with what the key does.
local descs = {
  zc = "Close fold (writes collapsed::)",
  zo = "Open fold (writes collapsed::)",
  za = "Toggle fold (writes collapsed::)",
  zC = "Close folds recursively (writes collapsed::)",
  zO = "Open folds recursively (writes collapsed::)",
  zA = "Toggle folds recursively (writes collapsed::)",
  zM = "Close all folds (writes collapsed::)",
  zR = "Open all folds (writes collapsed::)",
}
for key, want in pairs(descs) do
  local desc = vim.fn.maparg(key, "n", false, true).desc
  if desc ~= "Logseq " .. want then
    fail(("%s is described as %s, expected %s"):format(key, vim.inspect(desc), want))
  end
end
io.stdout:write("each fold key has its own description\n")
if not vim.wait(20000, function()
  return vim.fn.foldlevel(4) > 0
end, 50) then
  fail("the server gave pages/Recipes.md no folds")
end

-- `zc` on - Apple cake writes the line after its properties, and the fold stays closed.
vim.api.nvim_win_set_cursor(0, { 3, 0 })
type_keys("zc")
expect({ [5] = "" }, "zc on - Apple cake")
if vim.fn.foldclosed(3) ~= 3 then
  fail("the fold at - Apple cake opened after zc wrote collapsed:: true")
end
-- After the server's next folding answer it is still closed.
-- fixed-wait: checks that the fold stays closed after the server answers, which no event can signal.
vim.wait(1000)
if vim.fn.foldclosed(3) ~= 3 then
  fail("the fold at - Apple cake opened after the server's folding answer")
end
io.stdout:write("zc on - Apple cake writes collapsed:: true after serves:: 8 and keeps the fold closed\n")

-- `u` takes the line back in one step, and `zo` removes it.
type_keys("u")
expect({}, "u after zc")
type_keys("zR")
vim.api.nvim_win_set_cursor(0, { 3, 0 })
type_keys("zc")
type_keys("zo")
expect({}, "zo on - Apple cake")
io.stdout:write("u undoes the written line, and zo removes it\n")

-- `zc` on a nested block writes the line at its indent plus two spaces.
vim.api.nvim_win_set_cursor(0, { 6, 0 })
type_keys("zc")
expect({ [6] = "\t" }, "zc on - Peel four")
io.stdout:write("zc on a nested block writes a tab and two spaces before collapsed:: true\n")

-- The closed fold draws its text at the columns the open line has: the tab's width of spaces,
-- then the bullet. Neovim draws a tab in fold text as one space, so a fold text that kept the tab
-- would start further left, under the indent guides and the bullet other plugins draw there.
local tab = (" "):rep(vim.fn.strdisplaywidth("\t"))
local folded = vim.fn.foldtextresult(6)
if folded:sub(1, #tab + 11) ~= tab .. "- Peel four" then
  fail("the fold at - Peel four reads '" .. folded .. "', not the block at its indent")
end
vim.cmd("redraw!")
local row = vim.fn.screenpos(0, 6, 1).row
local textoff = vim.fn.getwininfo(vim.api.nvim_get_current_win())[1].textoff
local cells = {}
for col = textoff + 1, textoff + #tab + 11 do
  cells[#cells + 1] = vim.fn.screenstring(row, col)
end
local drawn = table.concat(cells)
if drawn ~= tab .. "- Peel four" then
  fail("the screen draws the fold at - Peel four as '" .. drawn .. "'")
end
io.stdout:write("the fold at - Peel four draws '" .. vim.trim(drawn) .. "' at the open line's columns\n")

-- `zM` writes it on every top-level block with children, and leaves the nested block's line,
-- whose fold sits inside its parent's closed fold. `zR` removes every line.
type_keys("zM")
expect({ [5] = "", [6] = "\t", [10] = "", [13] = "" }, "zM")
type_keys("zR")
expect({}, "zR")
io.stdout:write("zM writes collapsed:: true on each block with children, and zR removes it\n")

-- A `/` search that lands in a closed fold opens it, as `'foldopen'` says, and the page keeps
-- `collapsed:: true`, as Logseq keeps it when its search lands in a collapsed block. A fold key on
-- another block leaves the line, and `zo` on the opened block removes it.
vim.api.nvim_win_set_cursor(0, { 3, 0 })
type_keys("zc")
expect({ [5] = "" }, "zc on - Apple cake before the search")
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("/Malus<CR>")
if vim.fn.foldclosed(3) ~= -1 then
  fail("the search for Malus did not open the fold at - Apple cake")
end
expect({ [5] = "" }, "a search that opens the fold at - Apple cake")
vim.api.nvim_win_set_cursor(0, { 10, 0 })
type_keys("zc")
expect({ [5] = "", [10] = "" }, "zc on - Pear tart after the search")
type_keys("zo")
expect({ [5] = "" }, "zo on - Pear tart after the search")
vim.api.nvim_win_set_cursor(0, { 3, 0 })
type_keys("zo")
expect({}, "zo on - Apple cake after the search")
io.stdout:write("a search that opens a fold keeps collapsed:: true until zo runs on the block\n")

-- A block without children gets no line.
vim.api.nvim_buf_set_lines(0, -1, -1, false, { "- Plain", "  type:: note" })
page = vim.deepcopy(lines())
vim.wait(1000)
vim.api.nvim_win_set_cursor(0, { #page - 1, 0 })
pcall(type_keys, "zc")
expect({}, "zc on a block without children")
io.stdout:write("zc on a block without children writes nothing\n")
vim.cmd("qall!")
