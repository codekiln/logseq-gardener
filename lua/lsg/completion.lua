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

-- Whether blink.cmp's Snippets source runs in the current buffer. It stays on in a file of another
-- type under the graph, such as logseq/config.edn or a script, and in a buffer with no file. friendly-snippets' Markdown
-- snippets are not Logseq's, and the menu preselects one that fuzzy-matches the word being typed,
-- such as `strikethrough` for `thought`, so Enter would insert it where a Logseq page needs a new
-- block. The server's own items, snippet-format ones too, come through the LSP source.
function M.snippets_enabled()
  local ok, lsg = pcall(require, "lsg")
  if not ok or not lsg.config.hide_snippets_source then
    return true
  end
  if vim.bo.filetype ~= "markdown" or vim.api.nvim_buf_get_name(0) == "" then
    return true
  end
  return not require("lsg.server").garden_root(0)
end

return M
