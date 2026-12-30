-- `:Lsg live`: open the current page in the live web view that `lsg lsp` serves. The view draws
-- the page from the unsaved buffer, redraws it as you type, and sends a block you edit in the
-- browser back to the buffer. The buffer's `lsg lsp` starts the view the first time it is asked
-- and stops it when it exits.
local M = {}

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
    vim.schedule(function()
      local _, open_err = vim.ui.open(result.url)
      if open_err then
        vim.notify("Lsg live: " .. open_err, vim.log.levels.WARN)
      end
    end)
  end, bufnr)
end

return M
