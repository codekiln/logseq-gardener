-- Start `lsg lsp` for Markdown buffers inside a Logseq graph, with Neovim's own
-- `vim.lsp.config` and `vim.lsp.enable`.
local M = {}

M.name = "logseq_gardener"

-- The folder at or above the buffer that holds `logseq/config.edn`, the file Logseq writes at
-- each graph root. `vim.fs.root` matches on the name it finds, so the function also checks that
-- `logseq/` holds the file.
---@param source integer|string a buffer number, or a file's path
---@return string?
function M.garden_root(source)
  return vim.fs.root(source, function(name, path)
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
    handlers = {
      -- `\jj`, `:Lsg page` and the other commands that open a page or journal ask Neovim to
      -- show it. From a window with 'winfixbuf', Neovim's own handler stops with E1513, so the
      -- page opens in another window.
      ["window/showDocument"] = function(err, params, ctx)
        local done
        if params and not params.external and params.takeFocus ~= false then
          done = select(2, require("lsg.window").for_buffer(vim.uri_to_bufnr(params.uri)))
        end
        local ok, answer = pcall(vim.lsp.handlers["window/showDocument"], err, params, ctx)
        if done then
          done()
        end
        if not ok then
          error(answer, 0)
        end
        return answer
      end,
    },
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
