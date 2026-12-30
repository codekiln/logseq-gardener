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

-- The blink.cmp sources that list plain words, by module: blink.cmp's own Buffer source, which takes
-- words from every visible window, and the plugins that list words from ripgrep, a dictionary or
-- Neovim's spell list. Logseq completes only pages, tags and properties, so in a Logseq page their
-- words would fill the menu, and Enter would accept one where a new block should start.
M.word_modules = {
  "blink.cmp.sources.buffer",
  "blink-ripgrep",
  "blink-cmp-dictionary",
  "blink-cmp-words",
  "blink-cmp-spell",
}

-- Whether a source that lists plain words runs in the current buffer: off in a Markdown page of a
-- Logseq graph, on in a file of another type under the graph and outside a graph.
function M.words_enabled()
  local ok, lsg = pcall(require, "lsg")
  if not ok or not lsg.config.hide_word_sources then
    return true
  end
  if vim.bo.filetype ~= "markdown" or vim.api.nvim_buf_get_name(0) == "" then
    return true
  end
  return not require("lsg.server").garden_root(0)
end

-- Wraps the `enabled` setting of each configured source that lists plain words, so the source stays
-- on wherever `M.words_enabled()` and its own setting both allow it. `lazy.lua` calls this on
-- blink.cmp's options.
---@param providers table<string, blink.cmp.SourceProviderConfig>
function M.hide_word_sources(providers)
  for name, provider in pairs(providers) do
    local module = provider.module or (name == "buffer" and "blink.cmp.sources.buffer") or ""
    local listed = vim.iter(M.word_modules):any(function(word_module)
      return module == word_module or vim.startswith(module, word_module .. ".")
    end)
    if listed then
      local enabled = provider.enabled
      provider.enabled = function(...)
        if not M.words_enabled() then
          return false
        end
        if type(enabled) == "function" then
          return enabled(...)
        end
        return enabled ~= false
      end
    end
  end
end

-- Returns the page name typed before the cursor and the column where that name starts, counted
-- from 1. Returns nothing unless the command line holds `:Lsg page `.
---@param context blink.cmp.Context
---@return string?, integer?
local function typed_page_name(context)
  if vim.fn.getcmdtype() ~= ":" then
    return
  end
  local before = context.line:sub(1, context.cursor[2])
  local start, typed = before:match("^%s*Lsg!?%s+page%s+()(.*)$")
  return typed, start
end

-- Whether the command line holds `:Lsg cards `, whose decks blink.cmp's menu keeps in the
-- server's order: each deck, then `All`. blink.cmp would sort them by name and put `All` first, so
-- the first `Tab` would write `All` instead of a deck (#1533).
---@param context blink.cmp.Context
---@return boolean
local function keeps_order(context)
  if vim.fn.getcmdtype() ~= ":" then
    return false
  end
  return context.line:sub(1, context.cursor[2]):match("^%s*Lsg!?%s+cards%s") ~= nil
end

-- Completes a page name after `:Lsg page ` for blink.cmp's command-line source, which `lazy.lua`
-- points here. blink.cmp's own source asks `:Lsg` to complete only the text before the word under
-- the cursor, such as `Person/` for `Person/Tiago`, and filters the server's first 100 names
-- itself, which can leave out the name being typed. `M.cmdline` asks the server for the whole
-- typed name on each keystroke and keeps the server's order. After `:Lsg cards `, it keeps the
-- decks in the order `:Lsg` gives them. Other command lines go to blink.cmp's source.
---@param source blink.cmp.Source blink.cmp's command-line source
---@param context blink.cmp.Context
---@param callback fun(response?: blink.cmp.CompletionResponse)
function M.cmdline(source, context, callback)
  if keeps_order(context) then
    return source:get_completions(context, function(response)
      for rank, item in ipairs(response and response.items or {}) do
        item.sortText = ("%05d"):format(rank)
      end
      callback(response)
    end)
  end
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

-- The label of the edit that writes a block reference in place of the text typed after `((`.
local REFERENCE_LABEL = "Reference the block"
local reference_ns = vim.api.nvim_create_namespace("lsg.completion.reference")

-- Neovim's `workspace/applyEdit` handler, and after a reference edit in the current buffer, the
-- cursor after the reference when it was on the typed text. Neovim keeps the cursor's column
-- through an edit that replaces the text around it, which would leave it inside the new id.
function M.apply_edit(err, params, ctx)
  local marks = {}
  local buf = vim.api.nvim_get_current_buf()
  local win = vim.api.nvim_get_current_win()
  local client = vim.lsp.get_client_by_id(ctx.client_id)
  if params and params.label == REFERENCE_LABEL and client then
    local changes = vim.list_extend({}, params.edit.documentChanges or {})
    if params.edit.changes then
      for uri, edits in pairs(params.edit.changes) do
        table.insert(changes, { textDocument = { uri = uri }, edits = edits })
      end
    end
    for _, change in ipairs(changes) do
      if change.textDocument and vim.uri_to_bufnr(change.textDocument.uri) == buf then
        for _, edit in ipairs(change.edits or {}) do
          if edit.newText:match("^[%x%-]+%)%)$") then
            local row = edit.range.start.line
            local line = vim.api.nvim_buf_get_lines(buf, row, row + 1, false)[1] or ""
            local start = vim.str_byteindex(line, client.offset_encoding, edit.range.start.character, false)
            local finish = vim.str_byteindex(line, client.offset_encoding, edit.range["end"].character, false)
            local cursor = vim.api.nvim_win_get_cursor(win)
            if cursor[1] == row + 1 and cursor[2] >= start and cursor[2] <= finish then
              local mark = vim.api.nvim_buf_set_extmark(buf, reference_ns, row, start, { right_gravity = false })
              table.insert(marks, { mark = mark, length = #edit.newText })
            end
          end
        end
      end
    end
  end
  local answer = vim.lsp.handlers["workspace/applyEdit"](err, params, ctx)
  for _, placed in ipairs(marks) do
    local at = vim.api.nvim_buf_get_extmark_by_id(buf, reference_ns, placed.mark, {})
    vim.api.nvim_buf_del_extmark(buf, reference_ns, placed.mark)
    if at[1] and answer and answer.applied and vim.api.nvim_win_is_valid(win) then
      vim.api.nvim_win_set_cursor(win, { at[1] + 1, at[2] + placed.length })
    end
  end
  return answer
end

return M
