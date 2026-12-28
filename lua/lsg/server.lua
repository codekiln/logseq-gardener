-- Start `lsg lsp` for Markdown buffers inside a Logseq graph, with Neovim's own
-- `vim.lsp.config` and `vim.lsp.enable`.
local M = {}

M.name = "logseq_gardener"

-- `vim.fs.root`, or nil when the path can't be made absolute. `vim.fs.root` starts a relative
-- path, such as an unnamed buffer's, from Neovim's working folder, and raises an assertion when
-- that folder no longer exists, as after its worktree is removed. Neovim then also leaves a new
-- buffer's name relative, such as `pages/New.md`.
---@param source integer|string a buffer number, or a file's path
---@param marker string|string[]|fun(name: string, path: string): boolean
---@return string?
function M.root(source, marker)
  local path = source
  if type(source) == "number" then
    path = vim.bo[source].buftype == "" and vim.api.nvim_buf_get_name(source) or ""
  end
  ---@cast path string
  local absolute = path:match("^/") or path:match("^\\") or path:match("^%a:") or path:match("^%a[%w+.-]*://")
  if not absolute and vim.uv.cwd() == nil then
    return nil
  end
  return vim.fs.root(source, marker)
end

-- The folder at or above the buffer that holds `logseq/config.edn`, the file Logseq writes at
-- each graph root. `vim.fs.root` matches on the name it finds, so the function also checks that
-- `logseq/` holds the file.
---@param source integer|string a buffer number, or a file's path
---@return string?
function M.garden_root(source)
  return M.root(source, function(name, path)
    return name == "logseq" and vim.uv.fs_stat(path .. "/logseq/config.edn") ~= nil
  end)
end

---@param config lsg.Config
function M.setup(config)
  vim.lsp.config(M.name, {
    cmd = config.cmd,
    filetypes = { "markdown" },
    -- A server starts only when `on_dir` is called, so a Markdown file outside a Logseq graph gets no
    -- `lsg lsp`.
    root_dir = function(bufnr, on_dir)
      local root = M.garden_root(bufnr)
      if root then
        on_dir(root)
      end
    end,
    commands = {
      -- The code lens on a namespace page runs this command.
      ["lsg.namespacePages"] = function(_, ctx)
        require("lsg.commands").hierarchy(ctx.bufnr)
      end,
    },
  })
  vim.lsp.enable(M.name)
end

-- The `lsg lsp` client attached to the buffer, or nil.
---@param bufnr? integer
---@return vim.lsp.Client?
function M.client(bufnr)
  return vim.lsp.get_clients({ name = M.name, bufnr = bufnr or vim.api.nvim_get_current_buf() })[1]
end

-- Whether the client's server offers the `workspace/executeCommand` command.
---@param client vim.lsp.Client
---@param command string
function M.offers(client, command)
  local provider = client.server_capabilities.executeCommandProvider
  return provider ~= nil and vim.list_contains(provider.commands or {}, command)
end

return M
