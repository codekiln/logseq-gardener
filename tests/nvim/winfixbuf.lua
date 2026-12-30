-- From a window with 'winfixbuf', as a reader keeps a lesson of the book beside the page they
-- edit, `:Lsg journal`, `\jj`, `:Lsg page`, `:Lsg hierarchy`, `:Lsg tutorial` and opening a link
-- from the link menu open the page in another window, and the fixed window keeps its buffer. With
-- no other window, the page opens in a new split. On pages/Recipes.md of a copy of the LSP fixture
-- garden. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local buf = vim.api.nvim_get_current_buf()
if
  not vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
  end, 50)
then
  fail("no logseq_gardener client attached")
end
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf })[1]
if
  not vim.wait(20000, function()
    local answer = client:request_sync("textDocument/documentSymbol", {
      textDocument = vim.lsp.util.make_text_document_params(buf),
    }, 1000, buf)
    return answer and answer.result and #answer.result > 0
  end, 100)
then
  fail("the server answered no document symbols for pages/Recipes.md")
end

-- Some messages reach the reader only through `vim.notify`: an error there fails the check.
local notify = vim.notify
vim.notify = function(message, level, opts)
  if level == vim.log.levels.ERROR then
    fail("notified: " .. tostring(message))
  end
  return notify(message, level, opts)
end

-- A layout like the book's: the page on the left, and on the right pages/Recipes.md kept with
-- 'winfixbuf', where the cursor starts. With `alone`, the fixed window is the only one.
local left, fixed
local function layout(alone)
  vim.cmd("silent! only!")
  vim.wo.winfixbuf = false
  vim.cmd("buffer " .. buf)
  left = vim.api.nvim_get_current_win()
  if not alone then
    vim.cmd("rightbelow vsplit")
  end
  fixed = vim.api.nvim_get_current_win()
  vim.wo[fixed].winfixbuf = true
  vim.api.nvim_win_set_cursor(fixed, { 1, 0 })
end

-- The file ending in `tail` opened in a window other than the fixed one, which still shows
-- pages/Recipes.md, and the cursor is in that window.
local function expect(how, tail, windows)
  local ok = vim.wait(5000, function()
    return vim.api.nvim_buf_get_name(0):sub(-#tail) == tail
  end, 50)
  if not ok then
    fail(("%s left the cursor on %s"):format(how, vim.api.nvim_buf_get_name(0)))
  end
  if vim.api.nvim_get_current_win() == fixed then
    fail(how .. " left the cursor in the window with winfixbuf")
  end
  if vim.api.nvim_win_get_buf(fixed) ~= buf then
    fail(how .. " changed the buffer of the window with winfixbuf")
  end
  local count = #vim.api.nvim_tabpage_list_wins(0)
  if count ~= windows then
    fail(("%s left %d windows, expected %d"):format(how, count, windows))
  end
  say(("%s from a window with winfixbuf opened %s in another window"):format(how, tail:sub(2)))
end

layout()
vim.cmd("Lsg journal 2026-01-02")
expect(":Lsg journal 2026-01-02", "/journals/2026_01_02.md", 2)
if vim.api.nvim_get_current_win() ~= left then
  fail(":Lsg journal opened the journal in a new window, not the free one beside it")
end

layout()
vim.api.nvim_feedkeys(vim.g.maplocalleader .. "jj", "mx", false)
expect(vim.g.maplocalleader .. "jj", "/journals/" .. os.date("%Y_%m_%d") .. ".md", 2)

layout()
vim.cmd("Lsg page Fruit")
expect(":Lsg page Fruit", "/pages/Fruit.md", 2)

-- With no other window, the page opens in a new split.
layout(true)
vim.cmd("Lsg page Fruit/Pear")
expect(":Lsg page Fruit/Pear with no other window", "/pages/Fruit___Pear.md", 2)

-- `:Lsg hierarchy` on pages/Fruit/Apple.md, kept with 'winfixbuf', picking ↑ Fruit.
layout()
vim.wo[fixed].winfixbuf = false
vim.cmd("edit pages/Fruit___Apple.md")
local apple = vim.api.nvim_get_current_buf()
vim.wo[fixed].winfixbuf = true
if
  not vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = apple }) > 0
  end, 50)
then
  fail("no logseq_gardener client attached to pages/Fruit___Apple.md")
end
local select = vim.ui.select
vim.ui.select = function(items, _, on_choice)
  for _, item in ipairs(items) do
    if item.up then
      return on_choice(item)
    end
  end
  fail(":Lsg hierarchy offered no parent")
end
vim.cmd("Lsg hierarchy")
local ok = vim.wait(5000, function()
  return vim.api.nvim_buf_get_name(0):sub(-#"/pages/Fruit.md") == "/pages/Fruit.md"
end, 50)
vim.ui.select = select
if not ok or vim.api.nvim_win_get_buf(fixed) ~= apple or vim.api.nvim_get_current_win() == fixed then
  fail(":Lsg hierarchy from a window with winfixbuf left the cursor on " .. vim.api.nvim_buf_get_name(0))
end
say(":Lsg hierarchy from a window with winfixbuf opened pages/Fruit.md in another window")

-- "Open the page" in the link menu, on [[Fruit/Apple]].
layout()
for lnum, line in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
  local col = line:find("[[Fruit/Apple]]", 1, true)
  if col then
    vim.api.nvim_win_set_cursor(fixed, { lnum, col + 3 })
    break
  end
end
require("lsg.link").open()
expect("Opening [[Fruit/Apple]]", "/pages/Fruit___Apple.md", 2)

layout()
vim.cmd("Lsg tutorial")
expect(":Lsg tutorial", "lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers.md", 2)

vim.cmd("qall!")
