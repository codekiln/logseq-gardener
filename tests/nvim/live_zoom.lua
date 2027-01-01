-- After `:Lsg live`, `:Lsg zoom` sends `lsg.liveZoom` with the page's URI and the zoomed block's
-- first line, or null for the whole page, only when the current window's zoom changes; entering a
-- window on the same page sends that window's zoom. The `lsg/zoom` request from the view zooms the
-- window, moves the cursor into the zoom and sends nothing back. On a copy of the LSP fixture
-- garden's pages/Recipes.md. Run by `mise run lsp:nvim-check`.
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

-- Every zoom sent, with "page" for the whole page.
local sent = {}
local request = client.request
client.request = function(self, method, params, ...)
  if method == "workspace/executeCommand" and params.command == "lsg.liveZoom" then
    if not vim.endswith(params.arguments[1], "/pages/Recipes.md") then
      fail("lsg.liveZoom named " .. params.arguments[1])
    end
    sent[#sent + 1] = params.arguments[2] == vim.NIL and "page" or params.arguments[2]
  end
  return request(self, method, params, ...)
end

vim.api.nvim_buf_set_lines(buf, 0, -1, false, { "- a", "\t- b", "\t\t- c", "- d" })
local function expect(zooms, why)
  if not vim.wait(2000, function()
    return vim.deep_equal(sent, zooms)
  end, 20) then
    fail(why .. ": sent " .. vim.inspect(sent) .. ", wanted " .. vim.inspect(zooms))
  end
end
local zoom = require("lsg.zoom")

-- Before `:Lsg live`, a zoom sends nothing.
vim.api.nvim_win_set_cursor(0, { 2, 0 })
vim.cmd("Lsg zoom")
vim.cmd("Lsg zoom out")
vim.cmd("Lsg zoom out")
expect({}, "a Neovim that never opened the live view sent a zoom")

local opened
vim.ui.open = function(url)
  opened = url
  return nil, nil
end
require("lsg.live").open(buf)
if not vim.wait(20000, function()
  return opened ~= nil
end, 50) then
  fail(":Lsg live opened no address")
end
expect({ "page" }, "opening the view did not send the window's zoom")

vim.api.nvim_win_set_cursor(0, { 2, 0 })
vim.cmd("Lsg zoom")
expect({ "page", 2 }, ":Lsg zoom")
vim.api.nvim_win_set_cursor(0, { 3, 0 })
vim.api.nvim_exec_autocmds("CursorMoved", { buffer = buf })
vim.cmd("Lsg zoom out")
expect({ "page", 2, 1 }, ":Lsg zoom out to the parent")
say(":Lsg zoom sends lsg.liveZoom with the zoomed block's first line, and a move inside the zoom sends nothing")

-- A window on the same page that isn't zoomed sends the whole page, and going back sends the zoom.
local first = vim.api.nvim_get_current_win()
vim.cmd("split")
expect({ "page", 2, 1, "page" }, "entering a window that isn't zoomed")
vim.api.nvim_set_current_win(first)
expect({ "page", 2, 1, "page", 1 }, "going back to the zoomed window")
say("entering another window on the page sends that window's zoom")

-- The view zooms this window into `c` on line 3: the cursor, on `a`, moves into the zoom, and
-- nothing goes back.
vim.api.nvim_win_set_cursor(first, { 1, 0 })
local uri = vim.uri_from_bufnr(buf)
local answer = require("lsg.live").zoom_request({ textDocument = { uri = uri }, line = 3 })
if not answer.applied or zoom.range(first) ~= 3 then
  fail("lsg/zoom with line 3 zoomed to " .. tostring(zoom.range(first)))
end
if vim.api.nvim_win_get_cursor(first)[1] ~= 3 then
  fail("the cursor stayed outside the zoom, on line " .. vim.api.nvim_win_get_cursor(first)[1])
end
vim.api.nvim_exec_autocmds("CursorMoved", { buffer = buf })
require("lsg.live").zoom_request({ textDocument = { uri = uri } })
if zoom.range(first) ~= nil then
  fail("lsg/zoom with no line left the window zoomed")
end
vim.api.nvim_exec_autocmds("CursorMoved", { buffer = buf })
vim.wait(200)
expect({ "page", 2, 1, "page", 1 }, "a zoom the view asked for went back to the view")
say("lsg/zoom zooms the window and moves the cursor into the zoom without sending it back")

-- With no window of the tab on the page, the current window opens it and zooms, and the window it
-- switched to sends nothing before the zoom.
vim.cmd("only")
vim.cmd("enew")
local answer2 = require("lsg.live").zoom_request({ textDocument = { uri = uri }, line = 2 })
local win = vim.api.nvim_get_current_win()
if not answer2.applied or vim.api.nvim_win_get_buf(win) ~= buf or zoom.range(win) ~= 2 then
  fail("lsg/zoom did not open the page zoomed into line 2: " .. vim.inspect(answer2))
end
vim.api.nvim_exec_autocmds("CursorMoved", { buffer = buf })
vim.wait(200)
expect({ "page", 2, 1, "page", 1 }, "opening the page for the view's zoom sent a zoom back")
say("lsg/zoom opens the page in the current window when no window shows it, and sends nothing back")

-- A window with winfixbuf refuses the page, and the request says so.
vim.cmd("enew")
vim.wo.winfixbuf = true
local refused = require("lsg.live").zoom_request({ textDocument = { uri = uri }, line = 2 })
if refused.applied or vim.api.nvim_win_get_buf(0) == buf then
  fail("lsg/zoom replaced a window with winfixbuf")
end
say("lsg/zoom leaves a window with winfixbuf alone")
vim.cmd("qall!")
