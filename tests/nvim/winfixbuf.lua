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

-- "Open the page" picked from the `\l` menu, on [[Fruit/Pear]].
layout()
for lnum, line in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
  local col = line:find("[[Fruit/Pear]]", 1, true)
  if col then
    vim.api.nvim_win_set_cursor(fixed, { lnum, col + 3 })
    break
  end
end
vim.ui.select = function(items, _, on_choice)
  on_choice(items[1])
end
require("lsg.link").menu()
vim.ui.select = select
expect("Open in the link menu on [[Fruit/Pear]]", "/pages/Fruit___Pear.md", 2)

-- A page already shown in a window opens there.
layout()
vim.cmd("rightbelow vsplit pages/Fruit.md")
vim.api.nvim_set_current_win(fixed)
local shown = vim.fn.win_findbuf(vim.fn.bufnr("pages/Fruit.md"))[1]
vim.cmd("Lsg page Fruit")
expect(":Lsg page Fruit with Fruit already open", "/pages/Fruit.md", 3)
if vim.api.nvim_get_current_win() ~= shown then
  fail(":Lsg page Fruit did not use the window that already showed it")
end

layout()
vim.cmd("Lsg tutorial")
expect(":Lsg tutorial", "lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers.md", 2)

-- The book's layout: a lesson kept on the right, the reader's page on the left. `\jj` in the
-- lesson asks the reader's graph, and `:Lsg tutorial` from the lesson moves the lesson window on.
layout(true)
vim.wo[left].winfixbuf = false
vim.cmd("vertical rightbelow Lsg tutorial 02")
fixed = vim.api.nvim_get_current_win()
vim.wo[fixed].winfixbuf = true
local lesson = vim.api.nvim_get_current_buf()
local function in_garden(name)
  return vim.uv.fs_realpath(vim.fs.dirname(vim.fs.dirname(name))) == vim.uv.fs_realpath(vim.fn.getcwd())
end
vim.cmd("Lsg tutorial 03")
if vim.api.nvim_get_current_win() ~= fixed or vim.api.nvim_buf_get_name(0):find("03%-") == nil then
  fail(":Lsg tutorial 03 from lesson 02 left the cursor on " .. vim.api.nvim_buf_get_name(0))
end
if not vim.wo[fixed].winfixbuf or vim.api.nvim_win_get_buf(left) ~= buf then
  fail(":Lsg tutorial 03 from lesson 02 changed the reader's window or dropped winfixbuf")
end
say(":Lsg tutorial 03 from lesson 02 opened lesson 03 in the lesson's window, which kept winfixbuf")
lesson = vim.api.nvim_get_current_buf()
if
  not vim.wait(20000, function()
    return vim.fn.maparg(vim.g.maplocalleader .. "jj", "n") ~= ""
  end, 50)
then
  fail("lesson 03 got no " .. vim.g.maplocalleader .. "jj key")
end
vim.api.nvim_feedkeys(vim.g.maplocalleader .. "jj", "mx", false)
local today = "/journals/" .. os.date("%Y_%m_%d") .. ".md"
if
  not vim.wait(5000, function()
    return vim.api.nvim_buf_get_name(0):sub(-#today) == today
  end, 50)
then
  fail(vim.g.maplocalleader .. "jj in a lesson left the cursor on " .. vim.api.nvim_buf_get_name(0))
end
if not in_garden(vim.api.nvim_buf_get_name(0)) then
  fail(vim.g.maplocalleader .. "jj in a lesson opened the book's journal " .. vim.api.nvim_buf_get_name(0))
end
if vim.api.nvim_get_current_win() ~= left or vim.api.nvim_win_get_buf(fixed) ~= lesson then
  fail(vim.g.maplocalleader .. "jj in a lesson did not open the journal in the reader's window")
end
say(vim.g.maplocalleader .. "jj in a lesson opened the reader's journal in the reader's window")

vim.cmd("qall!")
