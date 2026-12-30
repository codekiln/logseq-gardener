-- One Neovim runs one `lsg lsp` for each garden, whatever path names the garden (issue #1937). On
-- pages/Recipes.md of a copy of the LSP fixture garden: a page opened through a symbolic link to
-- the garden, the garden start screen's client asked for through that link, `:lsp restart` and a
-- change to logseq/config.edn each leave one client and one `lsg lsp` process. A second client
-- forced onto the garden makes `:checkhealth lsg` warn, and a copy of the garden, as a worktree
-- is, gets a client of its own. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local server = require("lsg.server")
local root = assert(vim.uv.fs_realpath(vim.fn.getcwd()))

local function clients()
  return vim.lsp.get_clients({ name = server.name })
end

-- The `lsg lsp` processes Neovim started, counted from `ps` so a process whose client Neovim has
-- already let go still counts.
local function processes()
  local result = vim.system({ "ps", "-A", "-o", "ppid=,args=" }, { text = true }):wait()
  local count = 0
  for line in (result.stdout or ""):gmatch("[^\n]+") do
    local ppid, args = line:match("^%s*(%d+)%s+(.*)$")
    if tonumber(ppid) == vim.fn.getpid() and args:match("lsg%S*%s+lsp$") then
      count = count + 1
    end
  end
  return count
end

local function describe()
  return vim.inspect(vim.tbl_map(function(client)
    return { id = client.id, root = client.root_dir, stopped = client:is_stopped() }
  end, clients()))
end

-- Wait until one client serves the garden, it has answered `initialize`, and one `lsg lsp` runs.
local function expect_one(what)
  local ok = vim.wait(20000, function()
    local running = clients()
    return #running == 1 and running[1].initialized and processes() == 1
  end, 50)
  if not ok then
    fail(("%s: expected one client and one lsg lsp, found clients %s and %d processes"):format(
      what,
      describe(),
      processes()
    ))
  end
  if #server.duplicates() > 0 then
    fail(what .. ": duplicates() found " .. vim.inspect(server.duplicates()))
  end
  io.stdout:write(what .. ": one client, one lsg lsp\n")
  return clients()[1]
end

local function attached(buf)
  return vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = server.name, bufnr = buf }) > 0
  end, 50)
end

if not attached(0) then
  fail("no client attached to pages/Recipes.md")
end
local first = expect_one("a page")
if first.root_dir ~= root then
  fail(("the client's root is %s, expected %s"):format(tostring(first.root_dir), root))
end

-- A page through a symbolic link to the garden's folder.
local link = vim.fs.dirname(root) .. "/garden-link"
vim.uv.fs_unlink(link)
assert(vim.uv.fs_symlink(root, link))
local recipes = vim.api.nvim_get_current_buf()
vim.cmd.edit(vim.fn.fnameescape(link .. "/pages/Fruit.md"))
local fruit = vim.api.nvim_get_current_buf()
if not attached(fruit) then
  fail("no client attached to pages/Fruit.md opened through a link")
end
local client = expect_one("a page through a link")
if not (client.attached_buffers[recipes] and client.attached_buffers[fruit]) then
  fail("both pages should be attached to one client: " .. describe())
end

-- The garden start screen asks for the client through the link.
local dashboard = require("lsg.dashboard").client(link)
if not dashboard or dashboard.id ~= client.id then
  fail(("the start screen's client through a link is %s, expected client %d"):format(
    dashboard and tostring(dashboard.id) or "nil",
    client.id
  ))
end
expect_one("the start screen's client through a link")

-- `:lsp restart` replaces the client, and the old `lsg lsp` exits.
vim.cmd("lsp restart " .. server.name)
local restarted = vim.wait(20000, function()
  local running = clients()
  return #running == 1 and running[1].id ~= client.id
end, 50)
if not restarted then
  fail("lsp restart did not replace client " .. client.id .. ": " .. describe())
end
client = expect_one(":lsp restart")

-- A change to logseq/config.edn reloads the running server.
local config = root .. "/logseq/config.edn"
local lines = vim.fn.readfile(config)
lines[#lines + 1] = ";; changed by the one_client check"
vim.fn.writefile(lines, config)
-- fixed-wait: checks that the change keeps the client, and no event says it won't replace it.
vim.wait(2000)
if expect_one("a logseq/config.edn change").id ~= client.id then
  fail("a logseq/config.edn change replaced the client")
end

-- A second client forced onto the garden through the link makes the health check warn.
local forced = vim.deepcopy(vim.lsp.config[server.name])
forced.name = server.name
forced.root_dir = link
local second = vim.lsp.start(forced, {
  attach = false,
  reuse_client = function()
    return false
  end,
})
-- `vim.lsp.get_clients` lists a client once it has answered `initialize`.
vim.wait(20000, function()
  return #clients() == 2
end, 50)
if not second or #server.duplicates() ~= 1 then
  fail("a second client through the link should be a duplicate: " .. describe())
end
local warnings = {}
local warn = vim.health.warn
vim.health.warn = function(message, advice)
  warnings[#warnings + 1] = { message = message, advice = advice }
end
require("lsg.health").check_duplicates()
vim.health.warn = warn
local warning = warnings[1]
if
  #warnings ~= 1
  or not warning.message:find(root, 1, true)
  or not warning.message:find(("ids %d, %d"):format(client.id, second), 1, true)
  or not vim.deep_equal(warning.advice, { ("Stop the newer one with :lua vim.lsp.get_client_by_id(%d):stop()"):format(second) })
then
  fail("unexpected health warnings: " .. vim.inspect(warnings))
end
io.stdout:write("a second client for the garden: " .. warning.message .. "\n")
vim.lsp.get_client_by_id(second):stop()
expect_one("after stopping the second client")

-- A copy of the garden, as a Git worktree is, holds its own files and gets its own client.
local copy = vim.fs.dirname(root) .. "/garden-copy"
vim.fn.delete(copy, "rf")
vim.fn.system({ "cp", "-R", root, copy })
vim.cmd.edit(vim.fn.fnameescape(copy .. "/pages/Fruit.md"))
if not attached(0) then
  fail("no client attached to a page of the garden's copy")
end
local two = vim.wait(20000, function()
  return #clients() == 2 and processes() == 2
end, 50)
if not two or #server.duplicates() ~= 0 then
  fail("the garden and its copy should have a client each: " .. describe())
end
io.stdout:write("a copy of the garden: its own client\n")

vim.uv.fs_unlink(link)
vim.cmd("qall!")
