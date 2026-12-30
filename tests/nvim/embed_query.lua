-- An embed shows the results of a query in the embedded page under the query's line, in the query
-- colours; `<leader>uQ`'s switch hides them, and a change to another page fetches them again. On a
-- copy of the LSP fixture garden with pages/Embedded Query.md and pages/Shows Embedded Query.md.
-- Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local function attached(buf)
  return vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
  end, 50)
end

local recipes = vim.api.nvim_get_current_buf()
if not attached(recipes) then
  fail("no logseq_gardener client attached to pages/Recipes.md")
end
vim.cmd("edit pages/Shows\\ Embedded\\ Query.md")
local buf = vim.api.nvim_get_current_buf()
if not attached(buf) then
  fail("no logseq_gardener client attached to pages/Shows Embedded Query.md")
end
local ns = require("lsg.embed").ns

-- Each virtual line under the embed as its text, and the highlight group of its last chunk.
local function shown()
  local out = {}
  for _, mark in ipairs(vim.api.nvim_buf_get_extmarks(buf, ns, 0, -1, { details = true })) do
    for _, line in ipairs(mark[4].virt_lines or {}) do
      out[#out + 1] = { text = line[1][1] .. line[2][1], group = line[2][2] }
    end
  end
  return out
end

local function has(text)
  for _, line in ipairs(shown()) do
    if line.text:find(text, 1, true) then
      return line
    end
  end
end

if not vim.wait(20000, function()
  return has("Live query · ") ~= nil
end, 50) then
  fail("the embed shows no results of its query: " .. vim.inspect(shown()))
end
local title = has("Live query · ")
if title.group ~= "LsgQueryTitle" then
  fail("the query's title is drawn with " .. title.group)
end
if not has("┃   ┃ • TODO write") then
  fail("the query's results leave out the embedded page's own task: " .. vim.inspect(shown()))
end
local count = tonumber(title.text:match("(%d+) result"))
say("the embed shows the embedded query's title and count in LsgQueryTitle")

require("lsg.query").set(false)
if has("Live query") then
  fail("with the query switch off, the embed still shows the query's results")
end
if not has("{{query (task TODO)}}") then
  fail("with the query switch off, the embed lost the query's own line")
end
require("lsg.query").set(true)
if not vim.wait(20000, function()
  return has("Live query · ") ~= nil
end, 50) then
  fail("turning the query switch on again showed no results")
end
say("the query switch hides the results and shows them again")

-- A new task on another page shows in the embedded query's count.
vim.cmd("split pages/Embedded\\ Query.md")
local other = vim.api.nvim_get_current_buf()
if not attached(other) then
  fail("no logseq_gardener client attached to pages/Embedded Query.md")
end
vim.api.nvim_buf_set_lines(other, -1, -1, false, { "- TODO test" })
if not vim.wait(20000, function()
  return has(("Live query · %d results"):format(count + 1)) ~= nil
end, 50) then
  fail("after a new task on the embedded page, the embed shows " .. vim.inspect(shown()))
end
say("a change to another page fetches the embedded query's results again")
vim.cmd("qall!")
