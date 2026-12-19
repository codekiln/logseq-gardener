-- lsg's settings for blink.cmp, which `lazy.lua` applies.
--
-- Whether blink.cmp's Path source runs in the current buffer: after `](../assets/`, `lsg lsp`
-- completes the files of the Logseq graph's `assets/` folder in the form Logseq writes, a space as
-- `%20` and the link closed with `)`, and the Path source would list the same files without
-- either. A server that completes asset files lists `/` among its completion trigger characters.
local M = {}

local server = require("lsg.server")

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

-- Returns the page name typed before the cursor and the column where that name starts, counted
-- from 1. Returns nothing unless the command line holds `:Lsg page ` or is the prompt that
-- `:Lsg page` opens when no name follows it.
---@param context blink.cmp.Context
---@return string?, integer?
local function typed_page_name(context)
  local before = context.line:sub(1, context.cursor[2])
  local kind = vim.fn.getcmdtype()
  if kind == ":" then
    local start, typed = before:match("^%s*Lsg!?%s+page%s+()(.*)$")
    return typed, start
  end
  if kind == "@" and vim.fn.getcmdcompltype():find("lsg'.commands'.complete_page", 1, true) then
    return before, 1
  end
end

-- Completes a page name after `:Lsg page ` for blink.cmp's command-line source, which `lazy.lua`
-- points here. blink.cmp's own source asks `:Lsg` to complete only the text before the word under
-- the cursor, such as `Person/` for `Person/Tiago`, and filters the server's first 100 names
-- itself, which can leave out the name being typed. `M.cmdline` asks the server for the whole
-- typed name on each keystroke and keeps the server's order. Other command lines go to
-- blink.cmp's source.
---@param source blink.cmp.Source blink.cmp's command-line source
---@param context blink.cmp.Context
---@param callback fun(response?: blink.cmp.CompletionResponse)
function M.cmdline(source, context, callback)
  local typed, start = typed_page_name(context)
  local client = typed and (server.client(0) or vim.lsp.get_clients({ name = server.name })[1])
  if not typed or not client or not server.offers(client, "lsg.pageNames") then
    return source:get_completions(context, callback)
  end
  local line = context.cursor[1] - 1
  local range = {
    start = { line = line, character = start - 1 },
    ["end"] = { line = line, character = context.cursor[2] },
  }
  local _, id = client:request("workspace/executeCommand", {
    command = "lsg.pageNames",
    arguments = { { typed = typed } },
  }, function(err, result)
    local items = {}
    for rank, name in ipairs((not err and result and result.names) or {}) do
      items[#items + 1] = {
        label = name,
        -- Every item ties on blink.cmp's score, so the menu keeps the server's order.
        filterText = typed,
        sortText = ("%05d"):format(rank),
        textEdit = { newText = name, insert = range, replace = range },
        kind = vim.lsp.protocol.CompletionItemKind.File,
      }
    end
    callback({ is_incomplete_forward = true, is_incomplete_backward = true, items = items })
  end)
  return function()
    if id then
      client:cancel_request(id)
    end
  end
end

return M
