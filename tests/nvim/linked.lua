-- `\L` on a page opens its linked references in a split below it: each block that links the page,
-- grouped by page, under its parents and with its children, as Logseq lists them below a page.
-- `:w` there saves each block you changed to its own page. Run by `mise run lsp:nvim-check` on a
-- copy of the LSP fixture garden.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function type_keys(keys)
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

local function read(path)
  return table.concat(vim.fn.readfile(path), "\n")
end

-- An error the server answers, such as for a view whose name is no URI, fails the check.
local server_errors = {}
local real_notify = vim.notify
vim.notify = function(message, level)
  if tostring(message):find("logseq_gardener:", 1, true) then
    table.insert(server_errors, message)
  end
  return real_notify(message, level)
end

-- A page whose name has a space, and two pages and a journal that link it: one block with a child,
-- one nested under a parent.
vim.fn.writefile({ "- The plan itself" }, "pages/Big plan.md")
vim.fn.writefile({
  "- Trips",
  "\t- Book the [[Big plan]]",
  "\t\t- by Friday",
  "- Unrelated",
}, "pages/Travel.md")
vim.fn.writefile({ "- Talked about the [[Big plan]]" }, "journals/2030_01_02.md")

vim.cmd.edit("pages/Big plan.md")
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
local page_win = vim.api.nvim_get_current_win()
local page = vim.api.nvim_get_current_buf()
-- The key comes once the server has said it offers lsg.linkedReferences.
if not vim.wait(20000, function()
  return vim.fn.maparg("\\L", "n") ~= ""
end, 50) then
  fail("\\L is not mapped on a page of the graph")
end
if vim.fn.maparg("gr", "n") == vim.fn.maparg("\\L", "n") then
  fail("gr runs the linked references view; it should stay LazyVim's references picker")
end
type_keys("\\L")
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_name(0):find("^lsg://linked/") ~= nil
end, 50) then
  fail("\\L left the window on " .. vim.api.nvim_buf_get_name(0))
end
local view = vim.api.nvim_get_current_buf()
if vim.api.nvim_get_current_win() == page_win or vim.api.nvim_win_get_buf(page_win) ~= page then
  fail("\\L did not open the view in a split beside the page")
end
local want = {
  "# Big plan · 2 Linked References",
  "",
  "## Jan 2nd, 2030",
  "- Talked about the [[Big plan]]",
  "",
  "## Travel › Trips",
  "- Book the [[Big plan]]",
  "\t- by Friday",
}
if not vim.wait(5000, function()
  return vim.deep_equal(vim.api.nvim_buf_get_lines(view, 0, -1, false), want)
end, 50) then
  fail("\\L showed " .. vim.inspect(vim.api.nvim_buf_get_lines(view, 0, -1, false)))
end
vim.wait(1000, function()
  return #server_errors > 0
end, 50)
if #server_errors > 0 then
  fail("lsg lsp answered the view with errors: " .. vim.inspect(server_errors))
end
io.stdout:write("\\L showed each linked reference under its page, journals first, its child with it\n")

-- Edit a block and add a child to it, edit the journal's block, and save.
vim.api.nvim_buf_set_lines(view, 6, 8, false, { "- Book the [[Big plan]] trains", "\t- by Friday", "\t- and the hotel" })
vim.api.nvim_buf_set_lines(view, 3, 4, false, { "- Talked about the [[Big plan]] with Ana" })
vim.cmd("write")
local travel_want = table.concat({
  "- Trips",
  "\t- Book the [[Big plan]] trains",
  "\t\t- by Friday",
  "\t\t- and the hotel",
  "- Unrelated",
}, "\n")
if not vim.wait(5000, function()
  return read("pages/Travel.md") == travel_want
end, 50) then
  fail(":w in the view wrote pages/Travel.md as " .. vim.inspect(read("pages/Travel.md")))
end
if read("journals/2030_01_02.md") ~= "- Talked about the [[Big plan]] with Ana" then
  fail(":w in the view wrote the journal as " .. vim.inspect(read("journals/2030_01_02.md")))
end
if vim.bo[view].modified then
  fail("the view still shows unsaved edits after :w")
end
io.stdout:write(":w saved each changed block to its own page, its indentation put back\n")

-- A block that no longer links the page leaves the view once it is saved.
vim.api.nvim_buf_set_lines(view, 3, 4, false, { "- Talked about the plan with Ana" })
vim.cmd("write")
if not vim.wait(5000, function()
  local lines = vim.api.nvim_buf_get_lines(view, 0, -1, false)
  return lines[1] == "# Big plan · 1 Linked Reference" and lines[3] == "## Travel › Trips"
end, 50) then
  fail("after :w the view shows " .. vim.inspect(vim.api.nvim_buf_get_lines(view, 0, -1, false)))
end
io.stdout:write("after :w the view showed the blocks that link the page now\n")

-- A changed title saves nothing and says which line.
vim.api.nvim_buf_set_lines(view, 2, 3, false, { "## Travel, renamed" })
local messages = {}
local notify = vim.notify
vim.notify = function(message)
  table.insert(messages, message)
end
vim.cmd("write")
vim.notify = notify
if not (messages[1] or ""):find("Line 3 is", 1, true) or not vim.bo[view].modified then
  fail(":w with a changed title said " .. vim.inspect(messages))
end
vim.cmd("silent undo")
io.stdout:write(":w with a changed title saved nothing and named the line\n")

-- <CR> on the child opens its page at that line.
vim.bo[view].modified = false
vim.api.nvim_win_set_cursor(0, { 5, 0 })
type_keys("<CR>")
if vim.api.nvim_buf_get_name(0):sub(-#"pages/Travel.md") ~= "pages/Travel.md" or vim.api.nvim_win_get_cursor(0)[1] ~= 3 then
  fail("<CR> in the view opened " .. vim.api.nvim_buf_get_name(0) .. " at line " .. vim.api.nvim_win_get_cursor(0)[1])
end
io.stdout:write("<CR> on a block's child opened its page at that line\n")

-- `\L` again from the page goes to the split that shows the view, rather than opening another.
vim.cmd.buffer(view)
vim.api.nvim_set_current_win(page_win)
local windows = #vim.api.nvim_list_wins()
type_keys("\\L")
if not vim.wait(5000, function()
  return vim.api.nvim_get_current_buf() == view
end, 50) or #vim.api.nvim_list_wins() ~= windows then
  fail("\\L a second time opened " .. #vim.api.nvim_list_wins() .. " windows, from " .. windows)
end
io.stdout:write("\\L a second time went to the split that already showed the view\n")

vim.cmd("qall!")
