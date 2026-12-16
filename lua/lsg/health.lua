-- `:checkhealth lsg`.
local server = require("lsg.server")

local M = {}

-- The plugin's version: `version` in the `Cargo.toml` at the plugin's root, which each release
-- updates.
---@return string?
function M.plugin_version()
  local here = debug.getinfo(1, "S").source:sub(2)
  local root = vim.fs.dirname(vim.fs.dirname(vim.fs.dirname(here)))
  local ok, lines = pcall(vim.fn.readfile, root .. "/Cargo.toml")
  if not ok then
    return nil
  end
  for _, line in ipairs(lines) do
    local version = line:match('^version%s*=%s*"([^"]+)"')
    if version then
      return version
    end
  end
end

-- The version `lsg --version` prints, or nil.
---@param cmd string
---@return string?
function M.lsg_version(cmd)
  local ok, result = pcall(function()
    return vim.system({ cmd, "--version" }, { text = true }):wait(5000)
  end)
  if not ok or result.code ~= 0 then
    return nil
  end
  return (result.stdout or ""):match("(%d+%.%d+%.%d+)")
end

-- Whether version `a` is older than version `b`.
function M.older(a, b)
  local x, y = vim.split(a, ".", { plain = true }), vim.split(b, ".", { plain = true })
  for i = 1, 3 do
    local p, q = tonumber(x[i]) or 0, tonumber(y[i]) or 0
    if p ~= q then
      return p < q
    end
  end
  return false
end

function M.check()
  local health = vim.health
  local config = require("lsg").config
  health.start("lsg")
  if vim.fn.has("nvim-0.12") == 1 then
    health.ok("Neovim " .. tostring(vim.version()))
  else
    health.error("lsg needs Neovim 0.12 or newer")
  end

  local cmd = config.cmd[1]
  local plugin = M.plugin_version()
  if vim.fn.executable(cmd) == 0 then
    health.error(cmd .. " is not on PATH", { "Install it, for example with `mise use -g github:codekiln/logseq-gardener`" })
  else
    local lsg = M.lsg_version(cmd)
    if not lsg then
      health.warn(cmd .. " --version printed no version")
    elseif plugin and M.older(lsg, plugin) then
      health.warn(("lsg %s is older than the plugin, %s"):format(lsg, plugin), { "Update lsg" })
    else
      health.ok(("lsg %s, plugin %s"):format(lsg, plugin or "unknown"))
    end
  end

  -- `:checkhealth` shows its report in a new tab, so the buffer to report on is the current one
  -- of the tab it came from.
  local bufnr = vim.api.nvim_get_current_buf()
  local from = vim.fn.tabpagenr("#")
  if vim.api.nvim_buf_get_name(bufnr):match("^health://") and from > 0 then
    local tab = vim.api.nvim_list_tabpages()[from]
    bufnr = vim.api.nvim_win_get_buf(vim.api.nvim_tabpage_get_win(tab))
  end
  local root = server.garden_root(bufnr)
  if root then
    health.ok("This buffer is in the Logseq graph " .. root)
    if server.client(bufnr) then
      health.ok("lsg lsp is attached to this buffer")
    else
      health.warn("lsg lsp is not attached to this buffer", { "Run :LspInfo, and check that setup() ran" })
    end
    M.check_marksman(bufnr, config)
  else
    health.info("This buffer is not in a Logseq graph (no logseq/config.edn at or above it)")
  end
  M.check_local_leader(config)
end

-- The local leader the plugin's keys use, as Neovim reads it: `\` when unset.
---@return string
function M.local_leader()
  local key = vim.g.maplocalleader
  if key == nil or key == "" then
    return "\\"
  end
  return key
end

-- Warn when the local leader is the leader, so the plugin's keys share their first key with the
-- `<leader>` menus, and give the line that puts LazyVim's default back.
---@param config lsg.Config
function M.check_local_leader(config)
  local leader = vim.g.mapleader
  if leader == nil or leader == "" then
    leader = "\\"
  end
  if M.local_leader() ~= leader then
    return
  end
  local actions = vim.tbl_keys(config.keys)
  table.sort(actions)
  local action = vim.iter(actions):find(function(a)
    local key = config.keys[a]
    return type(key) == "string" and key:find("^<localleader>") ~= nil
  end) or "task"
  local name = leader == " " and "Space" or leader
  vim.health.warn(
    ("The local leader is the leader (%s), so the plugin's <localleader> keys share their first key with the <leader> menus"):format(name),
    {
      'To use LazyVim\'s default local leader, add this line to lua/config/options.lua:  vim.g.maplocalleader = "\\\\"',
      ('To keep %s, move a key in the plugin\'s keys option, or set it to false to leave it unset, for example:  opts = { keys = { %s = false } }'):format(name, action),
    }
  )
end

-- Warn when Marksman is attached to a Logseq graph's buffer although the plugin keeps it out, which
-- happens when another config sets its own Marksman `root_dir`.
---@param bufnr integer
---@param config lsg.Config
function M.check_marksman(bufnr, config)
  if not config.exclude_markdown_tools then
    return
  end
  if #vim.lsp.get_clients({ name = "marksman", bufnr = bufnr }) == 0 then
    return
  end
  vim.health.warn("Marksman is attached to this buffer in a Logseq graph, so another config replaced the plugin's root_dir for it", {
    "To stop it now, run  :lsp stop marksman",
    "To keep it out of Logseq graphs, start your own Marksman root_dir with the plugin's test:",
    '  root_dir = function(bufnr, on_dir) if require("lsg").garden_root(bufnr) then return end on_dir(vim.fs.root(bufnr, { ".marksman.toml", ".git" })) end',
  })
end

return M
