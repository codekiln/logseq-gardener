-- Whether blink.cmp's Path source runs in the current buffer. After `](../assets/`, `lsg lsp`
-- completes the files of the Logseq graph's `assets/` folder in the form Logseq writes, a space as
-- `%20` and the link closed with `)`, and the Path source would list the same files without
-- either. A server that completes asset files lists `/` among its completion trigger characters.
local M = {}

function M.path_enabled()
  local ok, lsg = pcall(require, "lsg")
  if not ok or not lsg.config.hide_path_source then
    return true
  end
  for _, client in ipairs(vim.lsp.get_clients({ bufnr = 0, name = require("lsg.server").name })) do
    local completion = client.server_capabilities.completionProvider
    if completion and vim.list_contains(completion.triggerCharacters or {}, "/") then
      return false
    end
  end
  return true
end

return M
