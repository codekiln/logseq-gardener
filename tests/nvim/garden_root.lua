-- `garden_root` on pages/Recipes.md of a copy of the LSP fixture garden: it finds the graph from a
-- page, from logseq/config.edn and from a special buffer in the graph's folder, finds none outside
-- the graph, and stays fast when pages/ holds thousands of files. blink.cmp asks for it several
-- times on each keystroke, so a slow answer held back the letters typed after `[[` (issue #1294).
-- Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local server = require("lsg.server")
local page = vim.api.nvim_buf_get_name(0)
local root = vim.fs.dirname(vim.fs.dirname(page))

local function expect(source, want, what)
  local got = server.garden_root(source)
  if got ~= want then
    fail(("garden_root of %s gave %s, expected %s"):format(what, tostring(got), tostring(want)))
  end
end

expect(0, root, "the page's buffer")
expect(page, root, "the page's path")
expect(root .. "/logseq/config.edn", root, "logseq/config.edn")
expect(root, root, "the graph's folder")
expect(vim.fs.dirname(root) .. "/notes.md", nil, "a file beside the graph")

-- A special buffer starts from the current folder, which is the graph's folder here.
local scratch = vim.api.nvim_create_buf(false, true)
expect(scratch, root, "a scratch buffer")

-- Files in pages/ that the server doesn't read, so only the folder's size changes.
for i = 1, 3000 do
  local file = assert(io.open(("%s/pages/filler-%04d.txt"):format(root, i), "w"))
  file:close()
end
local calls = 200
local started = vim.uv.hrtime()
for _ = 1, calls do
  server.garden_root(page)
end
local elapsed = (vim.uv.hrtime() - started) / 1e6
if elapsed > 100 then
  fail(("%d calls of garden_root took %.0f ms with 3000 files in pages/; listing the folder is too slow"):format(calls, elapsed))
end
io.stdout:write(("garden_root: %d calls in %.1f ms with 3000 files in pages/\n"):format(calls, elapsed))
vim.cmd("qall!")
