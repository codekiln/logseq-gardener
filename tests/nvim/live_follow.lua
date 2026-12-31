-- After `:Lsg live`, a link clicked in the browser opens its page in Neovim and `<C-o>` comes
-- back, a block clicked there moves the cursor to it, entering another page's buffer sends `lsg.liveFollow` with its URI, so the browser
-- follows; a terminal buffer sends nothing, and `<leader>uV` turns following off and on, sending
-- the current page when it comes back on, and `:Lsg live` tells the server whether it is on. On a copy of the LSP fixture garden's
-- pages/Recipes.md. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached to pages/Recipes.md")
end
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf })[1]

-- Every page sent to follow. The plugin sends from the BufEnter and LspAttach autocommands, which
-- run before `:edit` returns and while the client attaches, so a check right after needs no wait.
local followed = {}
-- The block line of each `lsg.liveCursor`, or `false` for one with no arguments.
local cursors = {}
local viewed = {}
local request = client.request
client.request = function(self, method, params, ...)
  if method == "workspace/executeCommand" and params.command == "lsg.liveFollow" then
    followed[#followed + 1] = params.arguments[1]
  end
  if method == "workspace/executeCommand" and params.command == "lsg.liveCursor" then
    cursors[#cursors + 1] = params.arguments[2] or false
  end
  if method == "workspace/executeCommand" and params.command == "lsg.liveView" then
    viewed[#viewed + 1] = params.arguments
  end
  return request(self, method, params, ...)
end
local function last()
  return followed[#followed] or ""
end

-- Before `:Lsg live`, a switch sends nothing.
local fruit = vim.fn.fnamemodify("pages/Fruit.md", ":p")
vim.cmd("edit " .. vim.fn.fnameescape(fruit))
vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50)
if #followed > 0 then
  fail("a Neovim that never opened the live view sent " .. last())
end

local opened
vim.ui.open = function(url)
  opened = url
  return nil, nil
end
vim.cmd("buffer " .. buf)
require("lsg.live").open(buf)
if not vim.wait(20000, function()
  return opened ~= nil
end, 50) then
  fail(":Lsg live opened no address")
end

-- A click in the browser posts the link's route to the view, which opens the page here.
local function curl(args)
  return vim.system(vim.list_extend({ "curl", "-s" }, args)):wait().stdout or ""
end
local base = opened:match("^(http://[^/]+)/")
local token = curl({ "-L", opened }):match('"token":"(%x+)"')
if not token then
  fail("the live view's page carries no token")
end
local route = curl({
  "-o",
  "/dev/null",
  "-w",
  "%{redirect_url}",
  "--get",
  "--data-urlencode",
  "file=" .. fruit,
  base .. "/_lsg/open",
}):match("^http://[^/]+(/.*)$")
curl({
  "-X",
  "POST",
  "-H",
  "X-Lsg-Live-Token: " .. token,
  "-H",
  "Content-Type: application/json",
  "--data",
  vim.json.encode({ route = route }),
  base .. "/_lsg/live/visit",
})
if not vim.wait(10000, function()
  return vim.endswith(vim.api.nvim_buf_get_name(0), "/pages/Fruit.md")
end, 20) then
  fail("a click on " .. tostring(route) .. " in the browser opened " .. vim.api.nvim_buf_get_name(0))
end
vim.cmd("execute \"normal! \\<C-o>\"")
if vim.api.nvim_get_current_buf() ~= buf then
  fail("<C-o> after a click did not return to pages/Recipes.md")
end
say("a click in the browser opens its page, and <C-o> comes back")

-- A click on a block posts its line too: Neovim's cursor goes to the start of the block's text,
-- `\t- [[Fruit/Apple]]` on line 5, and the plugin reports that block once, which the browser
-- that was clicked takes as the block it already shows.
local before = #cursors
-- The browser names the page version it shows, now drawn from this Neovim's buffer.
local version = tonumber(curl({ base .. route }):match('"version":(%d+)'))
curl({
  "-X",
  "POST",
  "-H",
  "X-Lsg-Live-Token: " .. token,
  "-H",
  "Content-Type: application/json",
  "--data",
  vim.json.encode({ route = route, line = 5, version = version }),
  base .. "/_lsg/live/visit",
})
if not vim.wait(10000, function()
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  return vim.endswith(vim.api.nvim_buf_get_name(0), "/pages/Fruit.md") and row == 5 and col == 3
end, 20) then
  fail("a click on a block left the cursor at " .. vim.inspect(vim.api.nvim_win_get_cursor(0)))
end
-- Headless Neovim runs no CursorMoved after a move, as live_cursor.lua notes.
vim.api.nvim_exec_autocmds("CursorMoved", { buffer = 0 })
vim.api.nvim_exec_autocmds("CursorMoved", { buffer = 0 })
local reported = vim.tbl_filter(function(line)
  return line == 5
end, vim.list_slice(cursors, before + 1))
if #reported ~= 1 or cursors[#cursors] ~= 5 then
  fail("after a click on a block the plugin reported " .. vim.inspect(vim.list_slice(cursors, before + 1)))
end
vim.cmd("execute \"normal! \\<C-o>\"")
if vim.api.nvim_get_current_buf() ~= buf then
  fail("<C-o> after a click on a block did not return to pages/Recipes.md")
end
say("a click on a block moves the cursor to its text, reported once, and <C-o> comes back")

vim.cmd("edit " .. vim.fn.fnameescape(fruit))
if not vim.wait(5000, function()
  return vim.endswith(last(), "/pages/Fruit.md")
end, 20) then
  fail("entering pages/Fruit.md sent no lsg.liveFollow, last: " .. last())
end
say("entering a page sends lsg.liveFollow with its URI")

local count = #followed
vim.cmd("terminal")
if #followed ~= count then
  fail("a terminal buffer sent " .. last())
end
say("a terminal buffer sends nothing")

vim.cmd("buffer " .. buf)
vim.wait(5000, function()
  return vim.endswith(last(), "/pages/Recipes.md")
end, 20)
local toggle = require("lsg.toggle").toggles.lsg_live_follow
toggle.set(false)
count = #followed
vim.cmd("edit " .. vim.fn.fnameescape(fruit))
if #followed ~= count then
  fail("with following off, a switch sent " .. last())
end
-- `:Lsg live` with following off tells the server, so a click moves only the browser.
require("lsg.live").open(vim.api.nvim_get_current_buf())
if not vim.wait(5000, function()
  return #viewed == 2
end, 20) or viewed[2][2].follow ~= false then
  fail(":Lsg live with following off sent " .. vim.inspect(viewed[2]))
end
toggle.set(true)
if not vim.wait(5000, function()
  return #followed > count and vim.endswith(last(), "/pages/Fruit.md")
end, 20) then
  fail("turning following on sent no lsg.liveFollow for the current page")
end
if vim.fn.maparg("<leader>uV", "n", false, true).buffer ~= 1 then
  fail("<leader>uV is not a buffer-local key in a page")
end
say("<leader>uV turns following off, and back on with the current page")
vim.cmd("qall!")
