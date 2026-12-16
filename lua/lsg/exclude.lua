-- Keeps Marksman and markdownlint out of Logseq graph buffers, through the setting each tool documents
-- for this: Marksman's `root_dir` in `vim.lsp.config`, and nvim-lint's `condition` in LazyVim.
-- Both report Logseq's own Markdown as errors, and `lsg lsp` already answers in a Logseq graph.
local server = require("lsg.server")

local M = {}

-- The markers nvim-lspconfig gives Marksman, used when no config names its own.
M.marksman_root_markers = { ".marksman.toml", ".git" }

-- Start Marksman outside Logseq graphs only. Outside a graph it finds its root as it would without
-- the plugin, and starts with no root when it finds none.
function M.marksman()
  vim.lsp.config("marksman", {
    root_dir = function(bufnr, on_dir)
      if server.garden_root(bufnr) then
        return
      end
      local markers = (vim.lsp.config.marksman or {}).root_markers or M.marksman_root_markers
      on_dir(vim.fs.root(bufnr, markers))
    end,
  })
end

-- nvim-lint's `condition` for `markdownlint-cli2`, a LazyVim setting: false for a file in a
-- Logseq graph.
---@param ctx { filename: string }
---@return boolean
function M.lint_enabled(ctx)
  if not require("lsg").config.exclude_markdown_tools then
    return true
  end
  return server.garden_root(ctx.filename) == nil
end

return M
