-- After `:Lsg live`, moving the cursor to another block sends `lsg.liveCursor` with the page's URI
-- and the block's first line; a move inside one block sends nothing, and `<leader>uV` turns it off
-- and on, telling the view to forget the cursor when it goes off and sending the cursor's block
-- when it comes back on. On a copy of the LSP fixture garden's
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

-- Every block line sent.
local sent = {}
local request = client.request
client.request = function(self, method, params, ...)
  if method == "workspace/executeCommand" and params.command == "lsg.liveCursor" and #params.arguments == 0 then
    sent[#sent + 1] = "forget"
  elseif method == "workspace/executeCommand" and params.command == "lsg.liveCursor" then
    if not vim.endswith(params.arguments[1], "/pages/Recipes.md") then
      fail("lsg.liveCursor named " .. params.arguments[1])
    end
    sent[#sent + 1] = params.arguments[2]
  end
  return request(self, method, params, ...)
end

vim.api.nvim_buf_set_lines(buf, 0, -1, false, { "- first", "  more of first", "\t- child", "- second" })
local function move(line)
  vim.api.nvim_win_set_cursor(0, { line, 0 })
  vim.api.nvim_exec_autocmds("CursorMoved", { buffer = buf })
end
local function expect(lines, why)
  if not vim.wait(2000, function()
    return vim.deep_equal(sent, lines)
  end, 20) then
    fail(why .. ": sent " .. vim.inspect(sent) .. ", wanted " .. vim.inspect(lines))
  end
end

-- Before `:Lsg live`, a move sends nothing.
move(3)
move(1)
expect({}, "a Neovim that never opened the live view sent a line")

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
expect({ 1 }, "opening the view did not send the cursor's block")

move(2)
expect({ 1 }, "a move inside the first block sent a line")
move(3)
move(4)
expect({ 1, 3, 4 }, "moves to other blocks")
say("moving to another block sends lsg.liveCursor with the block's first line, and a move inside one sends nothing")

local toggle = require("lsg.toggle").toggles.lsg_live_follow
toggle.set(false)
move(1)
expect({ 1, 3, 4, "forget" }, "turning following off did not tell the view to forget, or a move sent a line")
toggle.set(true)
expect({ 1, 3, 4, "forget", 1 }, "turning following on did not send the cursor's block")
say("<leader>uV turns cursor following off, and back on with the cursor's block")
vim.cmd("qall!")
