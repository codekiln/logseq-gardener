-- The garden start screen: snacks.nvim's dashboard in LazyVim, started with no file in a copy of
-- the LSP fixture garden. A headless Neovim opens no dashboard by itself, so the check draws it in
-- the current window and reads the screen's lines. Run by `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden = vim.fn.getcwd()
local outside = vim.fn.fnamemodify(garden, ":h") .. "/outside"
vim.fn.mkdir(outside, "p")
vim.fn.writefile({ "# notes" }, outside .. "/notes.md")

-- Recent files: a page and a journal of the garden, a file outside it, and a file of the garden's
-- `logseq/` folder, which is no page.
vim.fn.mkdir(garden .. "/logseq/bak", "p")
vim.fn.writefile({ "- old" }, garden .. "/logseq/bak/old.md")
vim.v.oldfiles = { garden .. "/pages/Recipes.md", outside .. "/notes.md", garden .. "/logseq/bak/old.md", garden .. "/journals/2026_01_02.md" }

-- Draws the dashboard in a new empty buffer in the current window, and returns its lines.
local function draw()
  vim.cmd("enew")
  local dashboard = Snacks.dashboard.open({ buf = vim.api.nvim_get_current_buf(), win = vim.api.nvim_get_current_win() })
  local lines = vim.api.nvim_buf_get_lines(dashboard.buf, 0, -1, false)
  return table.concat(lines, "\n"), dashboard.buf
end

local screen = draw()
for _, text in ipairs({ "Logseq graph garden", "Today's journal", "All pages", "Review flashcards", "The LazyVim Logseq book", "Recipes", "journals/2026_01_02", "Find File" }) do
  if not screen:find(text, 1, true) then
    fail("the dashboard in the garden lacks " .. text .. ":\n" .. screen)
  end
end
if screen:find("notes", 1, true) or screen:find("bak", 1, true) then
  fail("the garden's recent pages list a file that is no page of the garden:\n" .. screen)
end
if screen:find("Logseq graph", 1, true) > screen:find("Find File", 1, true) then
  fail("the garden section is below LazyVim's keys:\n" .. screen)
end
-- The section's keys meet none of LazyVim's dashboard keys.
for _, item in ipairs(Snacks.config.dashboard.preset.keys) do
  if vim.list_contains({ "t", "h", "a", "F", "b" }, item.key) then
    fail("the garden section's key " .. item.key .. " is LazyVim's " .. tostring(item.desc))
  end
end
for _, key in ipairs({ "t", "h", "a", "F", "b", "f", "g", "r", "1", "2" }) do
  if vim.fn.maparg(key, "n", false, true).buffer ~= 1 then
    fail("the dashboard has no key " .. key)
  end
end
say("in the garden the dashboard shows the garden section above LazyVim's keys, with the garden's recent pages")

-- `a`, with no client running yet, starts the garden's lsg lsp and then `:Lsg page ` on the
-- command line; the page name typed after it opens the page.
if #vim.lsp.get_clients({ name = "logseq_gardener" }) ~= 0 then
  fail("a client ran before any dashboard key")
end
vim.api.nvim_feedkeys("a", "x", false)
if not vim.wait(30000, function()
  local client = vim.lsp.get_clients({ name = "logseq_gardener" })[1]
  return client ~= nil and client.initialized == true
end, 50) then
  fail("a on the dashboard started no lsg lsp")
end
vim.wait(200)
vim.api.nvim_feedkeys("Recipes\r", "x", false)
if not vim.wait(10000, function()
  return vim.api.nvim_buf_get_name(0) == garden .. "/pages/Recipes.md"
end, 50) then
  fail("a, Recipes and Enter on the dashboard opened " .. vim.inspect(vim.api.nvim_buf_get_name(0)))
end
local client = vim.lsp.get_clients({ name = "logseq_gardener" })[1]
if client.root_dir ~= garden then
  fail("the dashboard's client has the root " .. tostring(client.root_dir))
end
say("a started lsg lsp for the garden and :Lsg page, which opened pages/Recipes.md")

-- `t` opens today's journal, which reuses the dashboard's client.
draw()
vim.api.nvim_feedkeys("t", "x", false)
local today = os.date("%Y_%m_%d")
if not vim.wait(30000, function()
  return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
end, 50) then
  fail("t on the dashboard opened " .. vim.api.nvim_buf_get_name(0))
end
if not vim.wait(10000, function()
  return vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 })[1] ~= nil
end, 50) then
  fail("no logseq_gardener client attached to today's journal")
end
if #vim.lsp.get_clients({ name = "logseq_gardener" }) ~= 1 then
  fail("the pages started a second client: " .. #vim.lsp.get_clients({ name = "logseq_gardener" }))
end
say("t opened journals/" .. today .. ".md, and every page reused the dashboard's client")

-- `1` opens the newest recent page of the garden.
draw()
vim.api.nvim_feedkeys("1", "x", false)
if vim.api.nvim_buf_get_name(0) ~= garden .. "/pages/Recipes.md" then
  fail("1 on the dashboard opened " .. vim.api.nvim_buf_get_name(0))
end
say("1 opened the garden's newest recent page")

-- With `start_screen = false` the dashboard is LazyVim's.
require("lsg").config.start_screen = false
screen = draw()
if screen:find("Logseq graph", 1, true) or not screen:find("Find File", 1, true) then
  fail("with start_screen = false the dashboard is:\n" .. screen)
end
require("lsg").config.start_screen = "dashboard"
say("with start_screen = false the dashboard has no garden section")

-- Outside a garden the dashboard is LazyVim's.
vim.cmd.cd(outside)
screen = draw()
if screen:find("Logseq graph", 1, true) or not screen:find("Find File", 1, true) then
  fail("outside a garden the dashboard is:\n" .. screen)
end
say("outside a garden the dashboard has no garden section")

vim.cmd("qa!")
