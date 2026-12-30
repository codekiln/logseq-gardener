-- `:Lsg preview`: open the current page in a browser, rendered as `lsg publish` renders it, from
-- the files on disk. One `lsg preview` runs per Logseq graph in this Neovim, started the first
-- time a page of that graph is previewed and stopped when Neovim exits. On Linux and macOS each
-- `lsg preview` of a graph connects to one shared server, which outlives this Neovim by a minute.
local M = {}

-- Each running server by its Logseq graph root: its address once it listens, the pages waiting
-- for that address, and the process.
---@type table<string, { url?: string, waiting: string[], process?: vim.SystemObj, log: string }>
M.servers = {}

-- The command that starts the server: the `cmd` option with `preview` in place of `lsp`.
---@param root string
---@return string[]
function M.command(root)
  local cmd = require("lsg").config.cmd
  -- While the plugin downloads its `lsg`, `cmd` is unset: run the `lsg` the server would fall back to.
  local base = { require("lsg.release").state.path or "lsg" }
  if type(cmd) == "table" and cmd[#cmd] == "lsp" then
    base = vim.list_slice(cmd, 1, #cmd - 1)
  end
  return vim.list_extend(base, { "preview", "--graph", root })
end

-- The address that opens the page of `file`, which the server answers with the page's own URL.
---@param url string the server's address, ending in `/`
---@param file string
function M.page_url(url, file)
  local encoded = file:gsub("[^%w%-%._~/]", function(char)
    return ("%%%02X"):format(char:byte())
  end)
  return url .. "_lsg/open?file=" .. encoded
end

local function open(url)
  local _, err = vim.ui.open(url)
  if err then
    vim.notify("Lsg preview: " .. err, vim.log.levels.WARN)
  end
end

-- Tell each server whose graph holds the written file that it changed, so the page shows the
-- change without waiting for the server's file watcher.
---@param file string the written file's full path
function M.saved(file)
  local real = vim.uv.fs_realpath(file) or file
  for root, server in pairs(M.servers) do
    local real_root = vim.uv.fs_realpath(root) or root
    if server.process and (vim.startswith(file, root .. "/") or vim.startswith(real, real_root .. "/")) then
      pcall(server.process.write, server.process, file .. "\n")
    end
  end
end

local function watch_writes()
  local group = vim.api.nvim_create_augroup("lsg_preview_writes", { clear = true })
  vim.api.nvim_create_autocmd("BufWritePost", {
    group = group,
    desc = "Tell lsg preview that a page was written",
    callback = function(args)
      if next(M.servers) then
        -- The file written, which `:w other.md` makes differ from the buffer's name.
        M.saved(vim.fs.normalize(vim.fn.fnamemodify(args.file, ":p")))
      end
    end,
  })
end

local function start(root, server)
  watch_writes()
  local ok, process = pcall(vim.system, M.command(root), {
    stdin = true,
    stdout = function(_, data)
      local url = data and data:match("^(%S+)")
      if url and not server.url then
        vim.schedule(function()
          server.url = url
          for _, file in ipairs(server.waiting) do
            open(M.page_url(url, file))
          end
          server.waiting = {}
        end)
      end
    end,
    stderr = function(_, data)
      if data then
        server.log = (server.log .. data):sub(-2000)
      end
    end,
  }, function(result)
    vim.schedule(function()
      if M.servers[root] == server then
        M.servers[root] = nil
      end
      if result.signal == 0 and result.code ~= 0 then
        -- `lsg` ends a failure with a line pointing at its help; name the error before it.
        local log = vim.trim(server.log)
        local last = log:match(".*\nerror: ([^\n]*)") or log:match("^error: ([^\n]*)") or log:match("([^\n]*)$") or ""
        vim.notify(("Lsg preview stopped: %s"):format(last), vim.log.levels.WARN)
      end
    end)
  end)
  if not ok then
    M.servers[root] = nil
    vim.notify("Lsg preview: cannot start " .. M.command(root)[1] .. ": " .. tostring(process), vim.log.levels.ERROR)
    return
  end
  server.process = process
end

-- Open the buffer's page in a browser.
---@param bufnr? integer
function M.open(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local file = vim.api.nvim_buf_get_name(bufnr)
  local root = require("lsg.server").garden_root(bufnr)
  if not root or file == "" then
    vim.notify("Lsg preview: this buffer is not a page of a Logseq graph", vim.log.levels.WARN)
    return
  end
  if vim.bo[bufnr].modified then
    vim.notify("Lsg preview shows the file on disk; write the buffer to see your changes", vim.log.levels.INFO)
  end
  local server = M.servers[root]
  if server and server.url then
    open(M.page_url(server.url, file))
    return
  end
  if server then
    table.insert(server.waiting, file)
    return
  end
  server = { waiting = { file }, log = "" }
  M.servers[root] = server
  start(root, server)
end

-- Stop every server this Neovim started.
function M.stop()
  for root, server in pairs(M.servers) do
    if server.process then
      server.process:kill(15)
    end
    M.servers[root] = nil
  end
end

return M
