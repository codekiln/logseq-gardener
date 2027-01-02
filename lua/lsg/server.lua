-- Start `lsg lsp` for Markdown buffers inside a Logseq graph, with Neovim's own
-- `vim.lsp.config` and `vim.lsp.enable`.
local M = {}

M.name = "logseq_gardener"

-- The path a search for a root starts from, as `vim.fs.root` takes it: the buffer's file, or ""
-- for the working folder when the buffer has no file or is a special buffer such as a terminal.
-- Nil when the path is relative and the working folder no longer exists, as `M.root` explains.
---@param source integer|string a buffer number, or a file's path
---@return string?
local function start(source)
  local path = source
  if type(source) == "number" then
    path = vim.bo[source].buftype == "" and vim.api.nvim_buf_get_name(source) or ""
  end
  ---@cast path string
  local absolute = path:match("^/") or path:match("^\\") or path:match("^%a:") or path:match("^%a[%w+.-]*://")
  if not absolute and vim.uv.cwd() == nil then
    return nil
  end
  return path
end

-- `vim.fs.root`, or nil when the path can't be made absolute. `vim.fs.root` starts a relative
-- path, such as an unnamed buffer's, from Neovim's working folder, and raises an assertion when
-- that folder no longer exists, as after its worktree is removed. Neovim then also leaves a new
-- buffer's name relative, such as `pages/New.md`.
---@param source integer|string a buffer number, or a file's path
---@param marker string|string[]|fun(name: string, path: string): boolean
---@return string?
function M.root(source, marker)
  if not start(source) then
    return nil
  end
  return vim.fs.root(source, marker)
end

-- The folder at or above the buffer that holds `logseq/config.edn`, the file Logseq writes at
-- each graph root, searched from where `start` says. blink.cmp asks for it several times on each
-- keystroke, through each source's `enabled`, so it looks for the file in each folder up the path,
-- instead of listing each folder as `vim.fs.root` with a function does: a graph's `pages/` can hold
-- thousands of files, and listing it on each keystroke held back the letters typed after `[[`
-- (issue #1294).
---@param source integer|string a buffer number, or a file's path
---@return string?
function M.garden_root(source)
  local path = start(source)
  local dir = path and vim.fs.abspath(path)
  while dir do
    if vim.uv.fs_stat(dir .. "/logseq/config.edn") then
      return dir
    end
    local parent = vim.fs.dirname(dir)
    dir = parent ~= dir and parent or nil
  end
end

-- The root a client gets: `M.garden_root` with symbolic links resolved, so two paths to one garden
-- name one root and `vim.lsp.start` reuses the running client (issue #1937). `M.garden_root` stays
-- unresolved because blink.cmp calls it on each keystroke, and a client starts far less often.
---@param source integer|string a buffer number, or a file's path
---@return string?
function M.lsp_root(source)
  local root = M.garden_root(source)
  return root and (vim.uv.fs_realpath(root) or root)
end

-- The running `lsg lsp` clients grouped by the real path of their root, keeping each garden that
-- has more than one, oldest client first. A Neovim should have at most one client per garden.
---@return { root: string, clients: vim.lsp.Client[] }[]
function M.duplicates()
  local by_root, order = {}, {}
  for _, client in ipairs(vim.lsp.get_clients({ name = M.name })) do
    local root = client.root_dir and (vim.uv.fs_realpath(client.root_dir) or client.root_dir)
    if root then
      if not by_root[root] then
        by_root[root] = {}
        order[#order + 1] = root
      end
      table.insert(by_root[root], client)
    end
  end
  local found = {}
  for _, root in ipairs(order) do
    local clients = by_root[root]
    if #clients > 1 then
      table.sort(clients, function(a, b)
        return a.id < b.id
      end)
      found[#found + 1] = { root = root, clients = clients }
    end
  end
  return found
end

-- When each garden's client last started again after its server ended, by the garden's root.
local restarted = {}

-- How long after one restart a garden's client is not started again, in seconds.
M.restart_interval = 60

-- Start the client again for the buffers of a garden whose `lsg lsp` ended without being asked,
-- as when the server that every Neovim on the garden shares ends. Restart only when Neovim would
-- report a crash: a client being stopped, by `:lsp stop`, `:lsp restart` or Neovim's exit, is
-- left alone. If the server ends again within `M.restart_interval` seconds, the buffers stay
-- without a client, and Neovim's message says the client quit.
---@param code integer
---@param signal integer
---@param client_id integer
function M.on_exit(code, signal, client_id)
  local client = vim.lsp.get_client_by_id(client_id)
  local root = client and client.root_dir
  -- `_is_stopping` is the field Neovim's own message about a quit client reads.
  local asked = client == nil or client._is_stopping
  if asked or root == nil or (code == 0 and (signal == 0 or signal == 15)) then
    return
  end
  local now = vim.uv.now() / 1000
  if restarted[root] and now - restarted[root] < M.restart_interval then
    return
  end
  restarted[root] = now
  -- Neovim removes the client two `vim.schedule` callbacks after it exits; start the new one after that.
  vim.defer_fn(function()
    if vim.v.exiting ~= vim.NIL then
      return
    end
    for _, bufnr in ipairs(vim.api.nvim_list_bufs()) do
      if vim.api.nvim_buf_is_loaded(bufnr) and vim.bo[bufnr].filetype == "markdown" and M.lsp_root(bufnr) == root then
        pcall(vim.api.nvim_exec_autocmds, "FileType", { group = "nvim.lsp.enable", buffer = bufnr })
      end
    end
  end, 100)
end

---@param config lsg.Config
function M.setup(config)
  vim.lsp.config(M.name, {
    cmd = config.cmd,
    filetypes = { "markdown" },
    -- A server starts only when `on_dir` is called, so a Markdown file outside a Logseq graph gets no
    -- `lsg lsp`.
    root_dir = function(bufnr, on_dir)
      local root = M.lsp_root(bufnr)
      if root then
        on_dir(root)
      end
    end,
    -- The plugin draws each embed itself, or with `embeds` off a block embed's first line, so the
    -- server leaves out the inlay hint it would show after a block embed.
    capabilities = { experimental = { lsgEmbeds = true } },
    -- Every Neovim on a garden shares one server, so when that server ends, the plugin starts the
    -- client again.
    on_exit = function(code, signal, client_id)
      M.on_exit(code, signal, client_id)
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
      -- The server's messages, such as the values a query finds when `gr` runs on it, go to
      -- `vim.notify`. LazyVim's noice.nvim replaces Neovim's own handler with one that drops them.
      ["window/showMessage"] = function(_, params)
        local levels = vim.log.levels
        local level = ({ levels.ERROR, levels.WARN, levels.INFO, levels.DEBUG })[params.type]
        vim.notify(params.message, level or levels.INFO, { title = "lsg" })
        return params
      end,
      -- A block reference shows its block's text in place of its id, and each other hint after a
      -- word and before a space goes after the space, so the line can break before the hint.
      ["textDocument/inlayHint"] = function(...)
        return require("lsg.hints").handler(...)
      end,
      -- The server asks for inlay hints again when a block that an open page shows changes, and an
      -- embed's lines may have changed with it.
      -- The plugins the garden's `:lsg/plugins` turns on, which turn on their Neovim parts.
      ["lsg/plugins"] = function(err, result, ctx)
        require("lsg.plugins").handler(err, result, ctx)
      end,
      -- Accepting a `((` item for a block with no id yet writes the reference once the server has
      -- the id, which leaves the cursor where typing stopped; the cursor goes after the reference.
      ["workspace/applyEdit"] = function(err, params, ctx)
        return require("lsg.completion").apply_edit(err, params, ctx)
      end,
      -- `Mod+Z` in the live view asks this Neovim to undo, or redo, in the page's buffer.
      ["lsg/undo"] = function(_, params)
        return require("lsg.live").undo(params)
      end,
      -- Add to favorites in the live view's More asks this Neovim to add the page, as `\F` does,
      -- so `logseq/config.edn` is saved as Logseq saves it.
      ["lsg/favorite"] = function(_, params)
        local uri = params and params.textDocument and params.textDocument.uri
        if uri then
          require("lsg.commands").toggle_favorite(vim.uri_to_bufnr(uri))
        end
        return vim.empty_dict()
      end,
      -- Delete page in the live view's More asks this Neovim to delete the page, as `\D` does,
      -- once the person said Yes in the browser, so the page's buffer closes with its file.
      ["lsg/deletePage"] = function(_, params)
        local uri = params and params.textDocument and params.textDocument.uri
        if uri then
          local bufnr = vim.uri_to_bufnr(uri)
          vim.schedule(function()
            require("lsg.commands").delete_page(bufnr, true)
          end)
        end
        return vim.empty_dict()
      end,
      -- A zoom in the live view asks this Neovim to zoom the window that shows the page.
      ["lsg/zoom"] = function(_, params)
        return require("lsg.live").zoom_request(params)
      end,
      ["workspace/inlayHint/refresh"] = function(err, result, ctx)
        local answer = vim.lsp.handlers["workspace/inlayHint/refresh"](err, result, ctx)
        require("lsg.embed").refresh(ctx.client_id)
        require("lsg.query").refresh(ctx.client_id)
        return answer
      end,
    },
    commands = {
      -- The code lens on a namespace page runs this command.
      ["lsg.namespacePages"] = function(_, ctx)
        require("lsg.commands").hierarchy(ctx.bufnr)
      end,
      -- The code lens on a referenced block runs this with the block's id.
      ["lsg.blockReferences"] = function(command, ctx)
        require("lsg.commands").block_references(command.arguments[1], ctx.bufnr)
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

-- What `lsg/status` says about the server the buffer's client talks to, or nil.
---@param bufnr? integer
---@return table?
function M.status(bufnr)
  local client = M.client(bufnr)
  if not client then
    return nil
  end
  local answer = client:request_sync("lsg/status", vim.empty_dict(), 2000, bufnr or vim.api.nvim_get_current_buf())
  return answer and answer.result or nil
end

-- Whether the client's server offers the `workspace/executeCommand` command.
---@param client vim.lsp.Client
---@param command string
function M.offers(client, command)
  local provider = client.server_capabilities.executeCommandProvider
  return provider ~= nil and vim.list_contains(provider.commands or {}, command)
end

return M
