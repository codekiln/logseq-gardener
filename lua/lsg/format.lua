-- Format a Logseq page with `lsg lsp` before each save, and keep other Markdown formatters off it.
--
-- LazyVim formats on save through conform.nvim when `vim.b.autoformat` allows it, and conform falls
-- back to the language server's formatting. In a Logseq graph buffer `keep_format` sets
-- `vim.b.autoformat = false`, so LazyVim's Markdown formatters, such as `markdownlint-cli2 --fix`,
-- leave Logseq's tabs alone. The save hook here formats with the `lsg` client alone, whatever
-- `vim.b.autoformat` says, so a config that turns off Markdown formatting still gets aligned tables.
-- To add a formatter, add a function to the SDK's format module; lsg lsp serves it and this file needs no change.
local server = require("lsg.server")

local M = {}

-- The function that stands in for conform's Markdown entry, and the entry it stands in for.
local wrapper, original

-- Make conform format a Logseq graph buffer with the `lsg` client alone, so LazyVim's `<leader>cf`
-- aligns the tables and runs no other Markdown formatter there. Other buffers keep the entry they
-- had. Without conform.nvim, or with no Markdown entry, this does nothing.
function M.route_conform()
  local ok, conform = pcall(require, "conform")
  if not ok or type(conform) ~= "table" or type(conform.formatters_by_ft) ~= "table" then
    return
  end
  local current = conform.formatters_by_ft.markdown
  if current == nil or current == wrapper then
    return
  end
  original = current
  wrapper = function(bufnr)
    if server.garden_root(bufnr) then
      return { lsp_format = "prefer", name = server.name }
    end
    if type(original) == "function" then
      return original(bufnr)
    end
    return original
  end
  conform.formatters_by_ft.markdown = wrapper
end

---@param client vim.lsp.Client
---@param buf integer
---@param config lsg.Config
function M.attach(client, buf, config)
  if config.keep_format then
    M.route_conform()
  end
  if not client:supports_method("textDocument/formatting") then
    return
  end
  local group = vim.api.nvim_create_augroup("lsg_format_" .. buf, { clear = true })
  vim.api.nvim_create_autocmd("BufWritePre", {
    group = group,
    buffer = buf,
    callback = function()
      if require("lsg").config.format then
        vim.lsp.buf.format({ bufnr = buf, id = client.id, timeout_ms = 1000 })
      end
    end,
  })
end

return M
