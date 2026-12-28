-- Start `lsg lsp` for Markdown buffers inside a Logseq graph, with Neovim's own
-- `vim.lsp.config` and `vim.lsp.enable`.
local M = {}

M.name = "logseq_gardener"

-- The folder at or above the buffer that holds `logseq/config.edn`, the file Logseq writes at
-- each graph root. It starts where `vim.fs.root` starts: the buffer's file, or the current folder
-- for a special buffer such as a terminal. blink.cmp asks for it several times on each keystroke,
-- through each source's `enabled`, so it looks for the file in each folder up the path, instead of
-- listing each folder as `vim.fs.root` with a function does: a graph's `pages/` can hold thousands of
-- files, and listing it on each keystroke held back the letters typed after `[[` (issue #1294).
---@param source integer|string a buffer number, or a file's path
---@return string?
function M.garden_root(source)
  local path = source
  if type(source) == "number" then
    path = vim.bo[source].buftype ~= "" and assert(vim.uv.cwd()) or vim.api.nvim_buf_get_name(source)
  end
  local dir = vim.fs.abspath(path)
  while dir do
    if vim.uv.fs_stat(dir .. "/logseq/config.edn") then
      return dir
    end
    local parent = vim.fs.dirname(dir)
    dir = parent ~= dir and parent or nil
  end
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
