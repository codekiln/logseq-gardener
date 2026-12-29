-- `\qe` on a query's block opens the blocks it matches in a buffer of their own, and `:w` there
-- saves each block you changed to its page, as Logseq edits a query's results in place. A page that
-- changed after the view showed it, such as with an unsaved edit in its own buffer, is not
-- overwritten. Run by `mise run lsp:nvim-check` on a copy of the LSP fixture garden.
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

-- A page with a query, whose name has a space, and a page with the blocks it matches: one with a
-- child, one nested under a parent, and one in the query's own page.
vim.fn.writefile({
  "- WAIT plan the trip",
  "\t- book the train",
  "- Errands",
  "\t- WAIT post the letter",
  "- Unrelated",
}, "pages/Trips.md")
vim.fn.writefile({ "- {{query (task WAIT)}}", "- WAIT water the plants" }, "pages/Waiting list.md")

vim.cmd.edit("pages/Waiting list.md")
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
local waiting = vim.api.nvim_get_current_buf()
vim.api.nvim_win_set_cursor(0, { 1, 0 })
-- The key comes once the server has said it offers lsg.queryResults.
if not vim.wait(20000, function()
  return vim.fn.maparg("\\qe", "n") ~= ""
end, 50) then
  fail("\\qe is not mapped on a page of the graph")
end
type_keys("\\qe")
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_name(0):find("^lsg://query/") ~= nil
end, 50) then
  fail("\\qe left the window on " .. vim.api.nvim_buf_get_name(0))
end
local view = vim.api.nvim_get_current_buf()
if vim.fn.bufnr("#") ~= waiting then
  fail("\\qe left the alternate file as " .. vim.fn.bufname("#") .. ", so Ctrl-^ would not come back")
end
local want = {
  "# Live query · 3 results",
  "",
  "## Trips",
  "- WAIT plan the trip",
  "\t- book the train",
  "",
  "## Trips › Errands",
  "- WAIT post the letter",
  "",
  "## Waiting list",
  "- WAIT water the plants",
}
if not vim.wait(5000, function()
  return vim.deep_equal(vim.api.nvim_buf_get_lines(view, 0, -1, false), want)
end, 50) then
  fail("\\qe showed " .. vim.inspect(vim.api.nvim_buf_get_lines(view, 0, -1, false)))
end
vim.wait(1000, function()
  return #server_errors > 0
end, 50)
if #server_errors > 0 then
  fail("lsg lsp answered the view with errors: " .. vim.inspect(server_errors))
end
io.stdout:write("\\qe showed each result under its page, its child with it, less its own indentation\n")

-- Edit two results of one page and one of another, add a child, and save.
vim.api.nvim_buf_set_lines(view, 3, 4, false, { "- WAIT plan the trip to Lisbon" })
vim.api.nvim_buf_set_lines(view, 7, 8, false, { "- DONE post the letter", "\t- at the corner" })
vim.api.nvim_buf_set_lines(view, 11, 12, false, { "- DONE water the plants" })
vim.cmd("write")
local trips_want = table.concat({
  "- WAIT plan the trip to Lisbon",
  "\t- book the train",
  "- Errands",
  "\t- DONE post the letter",
  "\t\t- at the corner",
  "- Unrelated",
}, "\n")
if not vim.wait(5000, function()
  return read("pages/Trips.md") == trips_want
end, 50) then
  fail(":w in the view wrote pages/Trips.md as " .. vim.inspect(read("pages/Trips.md")))
end
if not vim.wait(5000, function()
  return vim.api.nvim_buf_get_lines(waiting, 1, 2, false)[1] == "- DONE water the plants" and not vim.bo[waiting].modified
end, 50) or read("pages/Waiting list.md") ~= "- {{query (task WAIT)}}\n- DONE water the plants" then
  fail(":w in the view wrote pages/Waiting list.md as " .. vim.inspect(read("pages/Waiting list.md")))
end
if vim.bo[view].modified then
  fail("the view still shows unsaved edits after :w")
end
io.stdout:write(":w saved each changed result to its page, its indentation put back\n")

-- The view asks again after the save: the results marked DONE no longer match.
if not vim.wait(5000, function()
  local lines = vim.api.nvim_buf_get_lines(view, 0, -1, false)
  return lines[1] == "# Live query · 1 result"
end, 50) then
  fail("after :w the view shows " .. vim.inspect(vim.api.nvim_buf_get_lines(view, 0, -1, false)))
end
io.stdout:write("after :w the view showed what the query matches now\n")

-- Save with the view's warnings collected, and return them.
local function write_collecting()
  local messages = {}
  local notify = vim.notify
  vim.notify = function(message, level)
    table.insert(messages, message)
    if level ~= vim.log.levels.WARN then
      notify(message, level)
    end
  end
  vim.cmd("write")
  vim.notify = notify
  return messages
end

-- Read pages/Trips.md into its buffer again, dropping its unsaved edit.
local trips = vim.fn.bufadd("pages/Trips.md")
vim.fn.bufload(trips)
local function revert_trips()
  vim.api.nvim_buf_call(trips, function()
    vim.cmd("silent edit!")
  end)
end

-- An unsaved edit in the result's own lines, made after the view showed it, stays: :w in the view
-- saves nothing and says why.
vim.api.nvim_buf_set_lines(trips, 0, 1, false, { "- WAIT plan the trip to Porto" })
vim.api.nvim_buf_set_lines(view, 3, 4, false, { "- WAIT plan the trip to Madrid" })
local messages = write_collecting()
if vim.api.nvim_buf_get_lines(trips, 0, 1, false)[1] ~= "- WAIT plan the trip to Porto" then
  fail(":w in the view replaced the unsaved edit in pages/Trips.md with " .. vim.api.nvim_buf_get_lines(trips, 0, 1, false)[1])
end
if read("pages/Trips.md") ~= trips_want then
  fail(":w in the view wrote pages/Trips.md while it held an unsaved edit: " .. vim.inspect(read("pages/Trips.md")))
end
if not (messages[1] or ""):find("Trips changed after this view showed it", 1, true) then
  fail(":w in the view said " .. vim.inspect(messages))
end
if not vim.bo[view].modified then
  fail("the refused save dropped the view's edit")
end
io.stdout:write(":w in the view left an unsaved edit in the result's lines and saved nothing\n")

-- An unsaved edit elsewhere in the page stays unsaved too: :w in the view would write it.
revert_trips()
vim.api.nvim_buf_set_lines(trips, 5, 6, false, { "- Unrelated, renamed" })
messages = write_collecting()
if read("pages/Trips.md") ~= trips_want or not vim.bo[trips].modified then
  fail(":w in the view saved the unsaved edit elsewhere in pages/Trips.md: " .. vim.inspect(read("pages/Trips.md")))
end
if not (messages[1] or ""):find("Trips has unsaved edits", 1, true) then
  fail(":w in the view with an unsaved edit elsewhere in its page said " .. vim.inspect(messages))
end
io.stdout:write(":w in the view left a page with an unsaved edit elsewhere alone\n")

-- With the page's buffer as its file, the edit saves.
revert_trips()
vim.cmd("write")
if not vim.wait(5000, function()
  return vim.fn.readfile("pages/Trips.md")[1] == "- WAIT plan the trip to Madrid"
end, 50) then
  fail(":w in the view did not save once the page was saved: " .. vim.inspect(read("pages/Trips.md")))
end
io.stdout:write(":w in the view saved once the page held no unsaved edit\n")

-- <CR> on a result's line opens its page at that line.
vim.api.nvim_win_set_cursor(0, { 5, 0 })
type_keys("<CR>")
if vim.api.nvim_get_current_buf() ~= trips or vim.api.nvim_win_get_cursor(0)[1] ~= 2 then
  fail("<CR> in the view opened " .. vim.api.nvim_buf_get_name(0) .. " at line " .. vim.api.nvim_win_get_cursor(0)[1])
end
io.stdout:write("<CR> on a result's child opened its page at that line\n")

-- When nothing matches any more, text typed in the view is not thrown away as saved.
vim.cmd.buffer(view)
vim.api.nvim_buf_set_lines(view, 3, 4, false, { "- DONE plan the trip to Madrid" })
vim.cmd("write")
if not vim.wait(5000, function()
  return vim.deep_equal(vim.api.nvim_buf_get_lines(view, 0, -1, false), { "# Live query · 0 results", "" })
end, 50) then
  fail("with nothing matching, the view shows " .. vim.inspect(vim.api.nvim_buf_get_lines(view, 0, -1, false)))
end
vim.api.nvim_buf_set_lines(view, -1, -1, false, { "- a new block" })
messages = write_collecting()
if not vim.bo[view].modified or not (messages[1] or ""):find("Line 3", 1, true) then
  fail("text typed in an empty view was taken as saved: " .. vim.inspect(messages))
end
io.stdout:write(":w in a view with no results kept the typed text and said why\n")

vim.cmd("qall!")
