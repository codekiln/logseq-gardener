-- `:Lsg live`: open the current page in the live web view that `lsg lsp` serves. The view draws
-- the page from the unsaved buffer, redraws it as you type, and sends a block you edit in the
-- browser back to the buffer. The buffer's `lsg lsp` starts the view the first time it is asked
-- and stops it when it exits. Once this Neovim has opened the view, the view follows each page
-- you enter, unless `live_follow` in `setup()` or the `lsg_live_follow` switch is off.
local M = {}

-- The ids of the clients this Neovim opened the live view through. Only these tell the view which
-- page you enter, so a Neovim that never opened the browser sends nothing.
M.opened = {}

-- Tell the live view that you entered the buffer's page, so the browser shows it. Sends nothing
-- while following is off, before this Neovim opened the view, or in a buffer with no `lsg lsp`,
-- such as a terminal or the file explorer.
---@param bufnr? integer
function M.follow(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  if not require("lsg").config.live_follow or vim.bo[bufnr].buftype ~= "" then
    return
  end
  local server = require("lsg.server")
  local client = server.client(bufnr)
  if not client or not M.opened[client.id] or not server.offers(client, "lsg.liveFollow") then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.liveFollow",
    arguments = { vim.uri_from_bufnr(bufnr) },
  }, function() end, bufnr)
end

-- Turn following on or off. Turning it on brings the browser to the current page at once.
---@param on boolean
function M.set_follow(on)
  require("lsg").config.live_follow = on
  if on then
    M.follow()
  end
end

-- Open the buffer's page in the live view.
---@param bufnr? integer
function M.open(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local server = require("lsg.server")
  local client = server.client(bufnr)
  if not client then
    vim.notify(
      "Lsg live: the live view needs lsg lsp attached to this buffer. Open a page of a Logseq graph.",
      vim.log.levels.WARN
    )
    return
  end
  if not server.offers(client, "lsg.liveView") then
    vim.notify("The running lsg lacks lsg.liveView. Update lsg to use this command.", vim.log.levels.WARN)
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.liveView",
    arguments = { vim.uri_from_bufnr(bufnr) },
  }, function(err, result)
    if err or type(result) ~= "table" or type(result.url) ~= "string" then
      vim.notify("Lsg live: " .. (err and err.message or "lsg lsp answered no address"), vim.log.levels.WARN)
      return
    end
    -- The server now follows this Neovim, the one that opened the view last.
    M.opened[client.id] = true
    vim.schedule(function()
      local _, open_err = vim.ui.open(result.url)
      if open_err then
        vim.notify("Lsg live: " .. open_err, vim.log.levels.WARN)
      end
    end)
  end, bufnr)
end

return M
