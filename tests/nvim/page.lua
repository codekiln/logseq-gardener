-- `:Lsg page` with the plugin's defaults, on pages/Recipes.md of a copy of the LSP fixture garden
-- in a folder of a git repository: completion of page names, a page opened by its title and by an
-- alias, and new pages that open as a buffer holding one empty bullet with no file on disk. Run by
-- `mise run lsp:nvim-check`.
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
local garden = vim.fn.getcwd()

local names = vim.fn.getcompletion("Lsg page Fruit/", "cmdline")
if not vim.tbl_contains(names, "Fruit/Apple") then
  fail(":Lsg page Fruit/ completes to " .. vim.inspect(names))
end
-- Neovim completes the last word, so a name with a space completes from that word.
local words = vim.fn.getcompletion("Lsg page multi w", "cmdline")
if not vim.tbl_contains(words, "word") then
  fail(":Lsg page multi w completes to " .. vim.inspect(words))
end
say(":Lsg page Fruit/ completes to " .. table.concat(names, ", ") .. ", and :Lsg page multi w to word")

-- Runs `:Lsg page name` and waits for the window to show `file`.
local function open(name, file)
  vim.cmd("Lsg page " .. name)
  local want = garden .. "/" .. file
  if not vim.wait(10000, function()
    return vim.api.nvim_buf_get_name(0) == want
  end, 50) then
    fail((":Lsg page %s showed %s, expected %s"):format(name, vim.api.nvim_buf_get_name(0), want))
  end
end

open("fruit/pear", "pages/Fruit___Pear.md")
say(":Lsg page fruit/pear opened pages/Fruit___Pear.md")
open("Malus", "pages/Fruit___Apple.md")
say(":Lsg page Malus opened pages/Fruit___Apple.md, the page with that alias")

local commands = require("lsg.commands")
local apple = vim.api.nvim_get_current_buf()
local namespace = commands.page_names("", apple).namespace
if namespace ~= "Fruit/" then
  fail("the server gives the namespace of Fruit/Apple as " .. vim.inspect(namespace))
end

-- `\P` asks the server nothing, so it types the namespace at once while the server is still
-- reading a large garden (#1570): from the title the server gave the top line, and before that
-- from the page's file name or `title::`.
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = apple })[1]
local asked = 0
local request, request_sync = client.request, client.request_sync
-- Counts only lsg's own commands, so a request from another plugin doesn't count.
local function count(params)
  if type(params) == "table" and type(params.command) == "string" and params.command:match("^lsg%.") then
    asked = asked + 1
  end
end
client.request = function(self, method, params, ...)
  count(params)
  return request(self, method, params, ...)
end
client.request_sync = function(self, method, params, ...)
  count(params)
  return request_sync(self, method, params, ...)
end
if not vim.wait(5000, function()
  return vim.b[apple].lsg_title == "Fruit/Apple"
end, 50) then
  fail("the server never gave Fruit/Apple a title: " .. vim.inspect(vim.b[apple].lsg_title))
end
local from_server = commands.page_namespace(apple)
vim.b[apple].lsg_title = nil
local from_file = commands.page_namespace(apple)
client.request, client.request_sync = request, request_sync
if from_server ~= "Fruit/" or from_file ~= "Fruit/" or asked ~= 0 then
  fail(("\\P on Fruit/Apple types %q from the server's title and %q from the file name, asking the server %d times"):format(
    from_server,
    from_file,
    asked
  ))
end
local page_title = require("lsg.title").page_title
local title = page_title(apple, { "Title:: Drinks/Old", "title:: Drinks/Tea", "- Green" })
if title ~= "Drinks/Tea" then
  fail("the last title:: before the first block gives the title " .. vim.inspect(title))
end
-- A page with no bullets: a title:: after its first line of text is no page property.
local body = page_title(apple, { "Some text", "title:: Drinks/Tea" })
if body ~= "Fruit/Apple" then
  fail("a title:: after the page's text gives the title " .. vim.inspect(body))
end
local is_journal = require("lsg.title").is_journal
if not is_journal("/g/daily/2026_12_28.md") or not is_journal("/g/journals/Notes.md") or is_journal("/g/notes/Fruit.md") then
  fail("a date-named file in any folder, or a file in journals/, should read as a journal before the server answers")
end
say("\\P on Fruit/Apple starts the name with Fruit/ without asking the server")

-- While the server is still reading the garden, completion of a page name answers at once with no
-- names, and one notice says why, until the server answers again.
local notices = {}
local notify = vim.notify
vim.notify = function(message)
  notices[#notices + 1] = message
end
local timed_out = 0
client.request_sync = function()
  timed_out = timed_out + 1
  return nil, "timeout"
end
local first = commands.page_names("Fruit/")
local started = vim.uv.hrtime()
local second = commands.page_names("Fruit/")
local waited = (vim.uv.hrtime() - started) / 1e6
client.request_sync = request_sync
local caught_up = vim.wait(5000, function()
  return #(commands.page_names("Fruit/").names or {}) > 0
end, 50)
vim.notify = notify
if next(first) or next(second) or timed_out ~= 1 or waited > 50 or #notices ~= 1 or not caught_up then
  fail(("while the server reads the garden, completion gave %s and %s, asked %d times, waited %d ms, noticed %s, caught up %s"):format(
    vim.inspect(first),
    vim.inspect(second),
    timed_out,
    waited,
    vim.inspect(notices),
    tostring(caught_up)
  ))
end
say("while the server reads the garden, completion answers at once and says: " .. notices[1])

for _, page in ipairs({ { "Fruit/Plum", "pages/Fruit___Plum.md" }, { "Fruit/Quince/Seed", "pages/Fruit___Quince___Seed.md" } }) do
  open(page[1], page[2])
  if not vim.wait(5000, function()
    return vim.deep_equal(vim.api.nvim_buf_get_lines(0, 0, -1, false), { "-" })
  end, 50) then
    fail(page[2] .. " holds " .. vim.inspect(vim.api.nvim_buf_get_lines(0, 0, -1, false)))
  end
  if vim.uv.fs_stat(garden .. "/" .. page[2]) then
    fail(":Lsg page " .. page[1] .. " wrote " .. page[2])
  end
  say((":Lsg page %s opened a buffer at %s holding -, with no file on disk"):format(page[1], page[2]))
end
if vim.uv.fs_stat(garden .. "/pages/Fruit___Quince.md") then
  fail(":Lsg page Fruit/Quince/Seed wrote pages/Fruit___Quince.md")
end
say(":Lsg page Fruit/Quince/Seed made no file for Fruit/Quince")
vim.cmd("qall!")
