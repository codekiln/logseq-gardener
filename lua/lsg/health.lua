-- `:checkhealth lsg`.
local server = require("lsg.server")

local M = {}

-- The plugin's version: `version` in the `Cargo.toml` at the plugin's root.
---@return string?
function M.plugin_version()
  return require("lsg.release").version()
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

function M.check()
  local health = vim.health
  local config = require("lsg").config
  health.start("lsg")
  if vim.fn.has("nvim-0.13") == 1 then
    health.ok("Neovim " .. tostring(vim.version()))
  elseif vim.fn.has("nvim-0.12") == 1 then
    -- Neovim 0.13 wraps a line by the text it shows, leaving out the text it hides (`:help news`).
    health.warn(
      "Neovim " .. tostring(vim.version()) .. " breaks a line early when the line has a link whose address Neovim hides",
      { "Upgrade to Neovim 0.13 or newer, which wraps a line by the text it shows" }
    )
  else
    health.error("lsg needs Neovim 0.12 or newer")
  end

  M.check_lsg(config)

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
      M.check_sharing(bufnr)
    else
      health.warn("lsg lsp is not attached to this buffer", { "Run :LspInfo, and check that setup() ran" })
    end
    M.check_marksman(bufnr, config)
  else
    health.info("This buffer is not in a Logseq graph (no logseq/config.edn at or above it)")
  end
  M.check_duplicates()
  M.check_local_leader(config)
  require("lsg.image").check()
  require("lsg.stall").check_health()
  M.check_plugins(bufnr)
end

-- Say whether the buffer's `lsg lsp` is the server every Neovim on the garden shares, and how many
-- editors use it.
---@param bufnr integer
function M.check_sharing(bufnr)
  local status = server.status(bufnr)
  if not status then
    return
  end
  if status.shared then
    vim.health.info(
      ("The graph's lsg lsp, process %s, is shared by %d %s"):format(
        tostring(status.pid),
        status.sessions or 1,
        status.sessions == 1 and "editor" or "editors"
      )
    )
  else
    vim.health.info(("lsg lsp, process %s, serves only this Neovim"):format(tostring(status.pid)))
  end
end

-- Warn for each garden that has more than one `lsg lsp` client in this Neovim. Each one reads and
-- indexes the whole garden, so a second one doubles the memory for nothing (issue #1937).
function M.check_duplicates()
  for _, found in ipairs(server.duplicates()) do
    local ids = vim.tbl_map(function(client)
      return tostring(client.id)
    end, found.clients)
    local newest = found.clients[#found.clients]
    vim.health.warn(
      ("The Logseq graph %s has %d lsg lsp clients, ids %s; each one indexes the whole graph"):format(
        found.root,
        #found.clients,
        table.concat(ids, ", ")
      ),
      { ("Stop the newer one with :lua vim.lsp.get_client_by_id(%d):stop()"):format(newest.id) }
    )
  end
end

-- For each garden `lsg lsp` serves, the plugins its `:lsg/plugins` turns on, as the latest
-- `lsg/plugins` notification lists them, with each plugin's parts and whether its Neovim part
-- runs.
---@param bufnr integer the buffer the report is about
function M.check_plugins(bufnr)
  local health = vim.health
  local plugins = require("lsg.plugins")
  health.start("lsg: plugins in :lsg/plugins")
  local clients = vim.lsp.get_clients({ name = server.name })
  if #clients == 0 then
    health.info("No garden is open, so no plugin is on")
    return
  end
  for _, client in ipairs(clients) do
    local garden = client.root_dir or client.name
    local list = plugins.lists[client.id]
    if not list then
      health.info(garden .. ": lsg lsp has not listed its plugins yet")
    elseif #list.plugins == 0 then
      health.info(garden .. ": no plugin is on")
    else
      local buffers = plugins.buffers(client)
      local here = vim.tbl_contains(buffers, bufnr) and bufnr or buffers[1]
      for _, plugin in ipairs(list.plugins) do
        local parts = table.concat(plugin.parts or {}, ", ")
        local line = ("%s: %s, with parts %s"):format(garden, plugin.id, parts)
        if not vim.tbl_contains(plugin.parts or {}, "neovim") then
          health.ok(line .. "; no Neovim part")
        elseif here and plugins.running(here, plugin.id) then
          health.ok(line .. "; its Neovim part is running")
        elseif not plugins.part(plugin.id) then
          health.warn(line .. "; this plugin's Neovim part is missing", {
            "Update the lsg Neovim plugin to the release of the lsg it runs",
          })
        else
          health.info(line .. "; its Neovim part runs once a page of the garden is open")
        end
        if plugin.id == "podcast-episode" then
          M.check_mpv(garden)
        end
      end
    end
  end
end

-- Whether `podcast-episode`'s Neovim part finds mpv, which plays a recording from a time.
---@param garden string
function M.check_mpv(garden)
  local health = vim.health
  local mpv = vim.fn.exepath("mpv")
  if mpv ~= "" then
    health.ok(("%s: podcast-episode plays recordings with %s"):format(garden, mpv))
  else
    health.warn(("%s: podcast-episode needs mpv to play from a time, and mpv is not on PATH"):format(garden), {
      "Install mpv from https://mpv.io, or with your package manager, such as `brew install mpv`",
      "Without mpv, :Lsg episode opens a recording URL in the browser at the time",
    })
  end
end

local sources = {
  option = "from the cmd option",
  build = "built in the plugin's folder",
  release = "downloaded for the plugin's release",
  path = "on PATH",
  earlier = "downloaded for an earlier release",
}

-- Report the `lsg` the plugin runs, where it came from, and whether its version is the plugin's.
---@param config lsg.Config
function M.check_lsg(config)
  local health = vim.health
  local release = require("lsg.release")
  local state = release.state
  local plugin = M.plugin_version()
  if state.downloading then
    health.info(("Downloading lsg %s for the plugin"):format(plugin or ""))
  end
  if state.error then
    health.warn("The download of the plugin's lsg failed: " .. state.error, {
      "Restart Neovim to try again, or run :Lazy build logseq-gardener",
      "To run an lsg you installed another way, set cmd = { \"lsg\", \"lsp\" }",
    })
  end
  if not release.target() and state.source ~= "option" and state.source ~= "build" then
    health.info(("lsg publishes no prebuilt lsg for %s on %s, so the plugin runs the lsg on PATH"):format(jit.os, jit.arch))
  end
  -- While a download runs, `cmd` is still unset, and the fallback is what would run.
  local cmd = config.cmd and config.cmd[1]
  local path = state.path or (cmd and vim.fn.exepath(cmd)) or ""
  if path == "" or vim.fn.executable(path) == 0 then
    health.error((cmd or "lsg") .. " is not on PATH", {
      "Install it, for example with `mise use -g github:codekiln/logseq-gardener`, or with `cargo install --git https://github.com/codekiln/logseq-gardener`",
    })
    return
  end
  local from = sources[state.source] or "on PATH"
  local lsg = M.lsg_version(path)
  if not lsg then
    health.warn(("lsg %s, at %s, printed no version"):format(from, path))
  elseif plugin and lsg ~= plugin then
    local advice
    if state.source == "option" then
      advice = { "Remove the cmd option, or update that lsg, so the plugin runs the lsg of its release" }
    elseif state.source == "build" then
      advice = { "Run cargo build --release in " .. release.root }
    elseif release.target() then
      advice = { "Restart Neovim to download the lsg of the plugin's release, or run :Lazy build logseq-gardener" }
    else
      advice = { "Update the lsg on PATH, for example with `mise use -g github:codekiln/logseq-gardener`" }
    end
    health.warn(("lsg %s %s, at %s, differs from the plugin's %s"):format(lsg, from, path, plugin), advice)
  else
    health.ok(("lsg %s %s, at %s; plugin %s"):format(lsg, from, path, plugin or "unknown"))
  end
  local on_path = vim.fn.exepath("lsg")
  if on_path ~= "" and on_path ~= path then
    local other = M.lsg_version(on_path)
    if other and other ~= lsg then
      health.info(("The lsg on PATH, %s, is %s; the plugin runs its own lsg %s"):format(on_path, other, lsg or ""))
    end
  end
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
