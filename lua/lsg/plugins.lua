-- First-party plugins in Neovim. A garden turns a plugin on with `:lsg/plugins` in its
-- `logseq/config.edn`; `lsg lsp` reads that key and sends `lsg/plugins` with each turned-on plugin
-- and its parts, when it starts and whenever the list changes. This module keeps each
-- `logseq_gardener` client's list and turns each plugin's Neovim part on or off for that client's
-- buffers, so two gardens open in one Neovim each follow their own list, and the person's Neovim
-- configuration needs no change.
--
-- A Neovim part is the module `lua/lsg/plugins/<id>.lua`, with `-` in the id written `_`, that
-- returns `attach(bufnr, client)` and `detach(bufnr)`.
local M = {}

-- The latest list from each client, by client id: `{ plugins = { { id, parts }, … } }`.
---@type table<integer, { plugins: { id: string, parts: string[] }[] }>
M.lists = {}

-- The Neovim parts running in each buffer, by buffer and then plugin id.
---@type table<integer, table<string, boolean>>
local running = {}

-- The Neovim part of the plugin with `id`, or nil when it has none.
---@param id string
---@return { attach: fun(bufnr: integer, client: vim.lsp.Client), detach: fun(bufnr: integer) }?
function M.part(id)
  local ok, part = pcall(require, "lsg.plugins." .. id:gsub("-", "_"))
  return ok and type(part) == "table" and part or nil
end

-- The ids of the plugins in the client's list that have a Neovim part.
---@param client_id integer
---@return table<string, boolean>
local function wanted(client_id)
  local ids = {}
  for _, plugin in ipairs((M.lists[client_id] or {}).plugins or {}) do
    if vim.tbl_contains(plugin.parts or {}, "neovim") and M.part(plugin.id) then
      ids[plugin.id] = true
    end
  end
  return ids
end

-- Turns on the parts the client's list holds and turns off the others, in one buffer.
---@param client vim.lsp.Client
---@param buf integer
function M.attach(client, buf)
  if not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  local want = wanted(client.id)
  local now = running[buf] or {}
  for id in pairs(now) do
    if not want[id] then
      M.part(id).detach(buf)
      now[id] = nil
    end
  end
  for id in vim.spairs(want) do
    if not now[id] then
      M.part(id).attach(buf, client)
      now[id] = true
    end
  end
  running[buf] = next(now) and now or nil
end

-- Turns off every part running in a buffer, as when `lsg lsp` leaves it.
---@param buf integer
function M.detach(buf)
  for id in pairs(running[buf] or {}) do
    local part = M.part(id)
    if part and vim.api.nvim_buf_is_valid(buf) then
      part.detach(buf)
    end
  end
  running[buf] = nil
end

-- Whether the plugin's Neovim part runs in the buffer.
---@param buf integer
---@param id string
---@return boolean
function M.running(buf, id)
  return (running[buf] or {})[id] == true
end

-- The buffers a client is attached to.
---@param client vim.lsp.Client
---@return integer[]
function M.buffers(client)
  return vim.tbl_keys(client.attached_buffers or {})
end

-- Handles `lsg/plugins` from a `logseq_gardener` client.
function M.handler(_, result, ctx)
  local client = vim.lsp.get_client_by_id(ctx.client_id)
  if not client or type(result) ~= "table" then
    return
  end
  M.lists[ctx.client_id] = { plugins = result.plugins or {} }
  for _, buf in ipairs(M.buffers(client)) do
    M.attach(client, buf)
  end
end

return M
