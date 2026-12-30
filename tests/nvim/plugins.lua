-- First-party plugins in Neovim, with the plugin's defaults, on a copy of the LSP fixture garden
-- whose `logseq/config.edn` turns on `:page-maturity` and `:sequence-header`, beside a second
-- copy at `../other` that turns on none: the stage after the title on the top line, a saved edit
-- changing it, no stage for a value that is not a stage or on a journal, `:checkhealth lsg`
-- listing the plugins, each garden following its own list, and an edit to `:lsg/plugins` turning
-- the part on and off in open buffers, and no `<localleader>e` where `:podcast-episode` is off. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

-- What the window's top line shows, without the space before it.
local function top_line()
  local value = vim.wo.winbar
  if value == "" then
    return ""
  end
  return vim.trim(vim.api.nvim_eval_statusline(value, { winid = 0, use_winbar = true }).str)
end

local function wait_top_line(want, what)
  if not vim.wait(20000, function()
    return top_line() == want
  end, 50) then
    fail(("%s: the top line reads %q, not %q"):format(what, top_line(), want))
  end
end

-- Write `text` to `path` and open it, waiting until `lsg lsp` attaches.
local function edit(path, text)
  vim.fn.mkdir(vim.fn.fnamemodify(path, ":h"), "p")
  vim.fn.writefile(vim.split(text, "\n"), path)
  vim.cmd("edit " .. vim.fn.fnameescape(path))
  if not vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
  end, 50) then
    fail("no logseq_gardener client attached to " .. path)
  end
end

-- Write `extra` before the closing brace of the fixture's `logseq/config.edn` in `garden`.
local fixture_config = table.concat(vim.fn.readfile("logseq/config.edn"), "\n")
local function set_config(garden, extra)
  local config = vim.trim(fixture_config):gsub("}%s*$", "") .. "\n " .. extra .. "}"
  vim.fn.writefile(vim.split(config, "\n"), garden .. "/logseq/config.edn")
end

local plugins = require("lsg.plugins")
local client
if not vim.wait(20000, function()
  client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 })[1]
  return client ~= nil and plugins.lists[client.id] ~= nil
end, 50) then
  fail("lsg lsp sent no lsg/plugins")
end

edit("pages/Notes.md", "maturity:: budding\n\n- A note.")
wait_top_line("Notes · Budding", "a page with maturity:: budding")
say("a page with maturity:: budding shows Notes · Budding on the top line")

vim.api.nvim_buf_set_lines(0, 0, 1, false, { "maturity:: evergreen" })
vim.cmd("silent write")
wait_top_line("Notes · Evergreen", "after saving maturity:: evergreen")
say("saving maturity:: evergreen shows Evergreen")

vim.api.nvim_buf_set_lines(0, 0, 1, false, { "maturity:: ripe" })
vim.cmd("silent write")
wait_top_line("Notes", "after saving maturity:: ripe")
say("a value that is not a stage shows only the title")
vim.api.nvim_buf_set_lines(0, 0, 1, false, { "maturity:: budding" })
vim.cmd("silent write")
wait_top_line("Notes · Budding", "after saving maturity:: budding again")

edit("journals/2026_01_09.md", "maturity:: seedling\n\n- A day.")
-- fixed-wait: checks that a journal shows no top line, and no event says none will show.
vim.wait(1000)
if vim.wo.winbar ~= "" then
  fail(("a journal shows the top line %q"):format(top_line()))
end
say("a journal shows no top line and no stage")

vim.cmd("edit pages/Notes.md")
vim.cmd("checkhealth lsg")
vim.wait(10000, function()
  return vim.bo.filetype == "checkhealth"
end, 50)
local report = table.concat(vim.api.nvim_buf_get_lines(0, 0, -1, false), "\n")
for _, text in ipairs({
  "page-maturity, with parts site, server, neovim; its Neovim part is running",
  "sequence-header, with parts site; no Neovim part",
}) do
  if not report:find(text, 1, true) then
    fail(":checkhealth lsg lacks " .. text .. ":\n" .. report)
  end
end
vim.cmd("tabclose")
say(":checkhealth lsg lists page-maturity with its Neovim part running and sequence-header with none")

-- A second garden that turns on no plugin.
local other = vim.uv.fs_realpath("..") .. "/other"
edit(other .. "/pages/Other.md", "maturity:: budding\n\n- Another note.")
wait_top_line("Other", "a page of a garden that turns on no plugin")
-- podcast-episode is off there, so the page has no \e and :Lsg episode shows the server's error.
if vim.fn.maparg("\\e", "n", false, true).desc == "Logseq Play episode from here" then
  fail("a garden without :podcast-episode has \\e")
end
do
  local shown = {}
  local notify = vim.notify
  vim.notify = function(message, ...)
    shown[#shown + 1] = message
    return notify(message, ...)
  end
  vim.cmd("Lsg episode")
  local found = vim.wait(10000, function()
    for _, message in ipairs(shown) do
      if message:find(":podcast-episode", 1, true) and message:find(":lsg/plugins", 1, true) then
        return true
      end
    end
    return false
  end, 50)
  vim.notify = notify
  if not found then
    fail(":Lsg episode in a garden without the plugin showed " .. vim.inspect(shown))
  end
end
say("a garden without :podcast-episode has no \\e, and :Lsg episode names the plugin and :lsg/plugins")
vim.cmd("buffer pages/Notes.md")
wait_top_line("Notes · Budding", "the first garden's page beside the second garden")
say("each garden follows its own :lsg/plugins")

-- Turning the plugin on in the second garden shows the stage without reopening the page.
set_config(other, ":lsg/plugins [:page-maturity]")
vim.cmd("buffer " .. vim.fn.fnameescape(other .. "/pages/Other.md"))
wait_top_line("Other · Budding", "after adding :page-maturity to the second garden")
say("adding :page-maturity turns the part on in an open page")

-- Turning it off in the first garden takes the stage away.
set_config(vim.fn.getcwd(), ":lsg/plugins [:sequence-header]")
vim.cmd("buffer pages/Notes.md")
wait_top_line("Notes", "after removing :page-maturity from the first garden")
say("removing :page-maturity turns the part off in an open page")

vim.cmd("qall!")
