-- `exclude_markdown_tools`, on by default, on pages/Recipes.md of a copy of the LSP fixture garden:
-- a stand-in Marksman starts for a Markdown file outside the Logseq graph and not for the Logseq graph's page,
-- markdownlint's condition is false in the Logseq graph only, and the health check's warnings give
-- their fixes. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

-- A Marksman that answers `initialize` in this process, so the check needs no Marksman install.
vim.lsp.config("marksman", {
  cmd = function()
    return {
      request = function(method, _, callback)
        if method == "initialize" then
          callback(nil, { capabilities = {} })
        else
          callback(nil, nil)
        end
        return true, 1
      end,
      notify = function()
        return true
      end,
      is_closing = function()
        return false
      end,
      terminate = function() end,
    }
  end,
  filetypes = { "markdown" },
  root_markers = { ".marksman.toml", ".git" },
})
vim.lsp.enable("marksman")

local garden = vim.api.nvim_get_current_buf()
vim.cmd("edit!")
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = garden }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
-- fixed-wait: checks that Marksman never attaches, and no event says it won't.
vim.wait(500)
if #vim.lsp.get_clients({ name = "marksman", bufnr = garden }) > 0 then
  fail("Marksman attached to the Logseq graph's page")
end

local lsg = require("lsg")
local root = lsg.garden_root(garden)
if not root or vim.uv.fs_stat(root .. "/logseq/config.edn") == nil then
  fail("garden_root returned " .. tostring(root))
end
local page = vim.api.nvim_buf_get_name(garden)
local exclude = require("lsg.exclude")
if exclude.lint_enabled({ filename = page }) then
  fail("markdownlint's condition is true for the Logseq graph's page")
end

-- A Markdown file beside the Logseq graph, outside it.
local outside = vim.fs.dirname(root) .. "/outside-notes.md"
vim.fn.writefile({ "# Notes" }, outside)
vim.cmd.edit(vim.fn.fnameescape(outside))
local other = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "marksman", bufnr = other }) > 0
end, 50) then
  fail("Marksman did not attach to a Markdown file outside the Logseq graph")
end
if lsg.garden_root(other) ~= nil then
  fail("garden_root found a Logseq graph for a file outside it")
end
if not exclude.lint_enabled({ filename = outside }) then
  fail("markdownlint's condition is false outside the Logseq graph")
end

-- The health check's warnings, each with advice that gives the fix.
local health = require("lsg.health")
local warnings = {}
local warn = vim.health.warn
vim.health.warn = function(message, advice)
  table.insert(warnings, { message = message, advice = table.concat(advice or {}, "\n") })
end
vim.g.mapleader, vim.g.maplocalleader = " ", " "
health.check_local_leader(lsg.config)
vim.g.mapleader, vim.g.maplocalleader = " ", "\\"
health.check_local_leader(lsg.config)
local get_clients = vim.lsp.get_clients
vim.lsp.get_clients = function(filter)
  if filter and filter.name == "marksman" then
    return { {} }
  end
  return get_clients(filter)
end
health.check_marksman(garden, lsg.config)
vim.lsp.get_clients = get_clients
vim.health.warn = warn

if #warnings ~= 2 then
  fail(("expected a local leader warning and a Marksman warning, got %d warnings"):format(#warnings))
end
if not warnings[1].message:find("Space") or not warnings[1].advice:find('vim.g.maplocalleader = "\\\\"', 1, true)
  or not warnings[1].advice:find("lua/config/options.lua", 1, true) then
  fail("the local leader warning does not give the line and the file: " .. warnings[1].advice)
end
if not warnings[2].advice:find(":lsp stop marksman", 1, true) or not warnings[2].advice:find('require("lsg").garden_root', 1, true) then
  fail("the Marksman warning does not give its fixes: " .. warnings[2].advice)
end
io.stdout:write("Marksman starts outside the Logseq graph and not in it, markdownlint's condition is false in the Logseq graph only, and both health warnings give their fixes\n")
vim.cmd("qall!")
