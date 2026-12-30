-- Every Neovim on a garden shares one `lsg lsp` server (issue #1974). On pages/Recipes.md of a
-- copy of the LSP fixture garden: `:checkhealth lsg` says the garden's server is shared and by how
-- many editors, a server that ends without being asked gets a new client for the page, and if the
-- server ends again within a minute, the page stays without a client. Run by `mise run lsp:nvim-check`,
-- which points XDG_RUNTIME_DIR at a folder of the check's own.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local server = require("lsg.server")

local function client()
  return vim.lsp.get_clients({ name = server.name, bufnr = 0 })[1]
end

-- The status of the server attached to the page, once a client is attached.
local function status()
  if not vim.wait(20000, function()
    return client() ~= nil and client().initialized
  end, 50) then
    fail("no logseq_gardener client attached to " .. vim.api.nvim_buf_get_name(0))
  end
  local answer = client():request_sync("lsg/status", vim.NIL, 20000, 0)
  if not answer or not answer.result then
    fail("lsg/status gave no result: " .. vim.inspect(answer))
  end
  return answer.result
end

local first = status()
if not first.shared or first.sessions ~= 1 then
  fail("the server is not shared by one editor: " .. vim.inspect(first))
end

vim.cmd("checkhealth lsg")
-- Neovim 0.13 writes the report while the checks run, and sets the buffer's filetype once they end.
vim.wait(10000, function()
  return vim.bo.filetype == "checkhealth"
end, 50)
local report = table.concat(vim.api.nvim_buf_get_lines(0, 0, -1, false), "\n")
local said = ("The graph's lsg lsp, process %d, is shared by 1 editor"):format(first.pid)
if not report:find(said, 1, true) then
  fail(":checkhealth lsg does not say " .. said .. ":\n" .. report)
end
vim.cmd("tabclose")

-- The server ends without being asked: the plugin starts a client for the page again.
vim.uv.kill(first.pid, "sigkill")
if not vim.wait(20000, function()
  local now = client()
  if now == nil or not now.initialized then
    return false
  end
  local answer = now:request_sync("lsg/status", vim.NIL, 2000, 0)
  return answer ~= nil and answer.result ~= nil and answer.result.pid ~= first.pid
end, 100) then
  fail("no new client attached after the shared server ended")
end
local second = status()
io.stdout:write(("the shared server %d ended, and the page's client started again on %d\n"):format(first.pid, second.pid))

-- The new server ends within the minute: the page stays without a client.
vim.uv.kill(second.pid, "sigkill")
if not vim.wait(20000, function()
  return client() == nil
end, 50) then
  fail("the client did not end with its server")
end
vim.wait(2000, function()
  return false
end, 100)
if client() ~= nil then
  fail("a client started again after the server ended again within a minute")
end
io.stdout:write("the server ended again within a minute, and the page stayed without a client\n")
vim.cmd("qall!")
