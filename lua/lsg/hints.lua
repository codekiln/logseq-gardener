-- Where Neovim draws `lsg lsp`'s inlay hints, so a line with one wraps at its words.
--
-- The server places a hint right after what it describes, such as the text of a block after its
-- `((uuid))`, set apart by a space before it. With 'linebreak' on, as LazyVim sets it, Neovim
-- counts a hint as part of the word before it, so it never breaks a line between the word and the
-- hint. When the word and the hint don't fit in what is left of the row, both move to the next row,
-- or the line breaks inside the word, such as at a `-` in the uuid, and leaves the row short.
--
-- When a space follows the word, the plugin draws the hint after that space instead, with the space
-- after the hint. The line reads the same, and Neovim can break it at the space before the hint.
local M = {}

-- Move each hint that sits between a word and a space to after the space.
---@param hints lsp.InlayHint[]
---@param bufnr integer
---@param encoding string the client's position encoding
---@return lsp.InlayHint[]
function M.place(hints, bufnr, encoding)
  local lines = {}
  for _, hint in ipairs(hints) do
    local row = hint.position.line
    if lines[row] == nil then
      lines[row] = vim.api.nvim_buf_get_lines(bufnr, row, row + 1, false)[1] or false
    end
    local line = lines[row]
    if line then
      local ok, col = pcall(vim.str_byteindex, line, encoding, hint.position.character, false)
      if ok and col > 0 and line:sub(col, col):match("%S") and line:sub(col + 1, col + 1):match("[ \t]") then
        -- A space or a tab takes one unit in every encoding.
        hint.position = { line = row, character = hint.position.character + 1 }
        hint.paddingLeft = false
        hint.paddingRight = true
      end
    end
  end
  return hints
end

-- The `textDocument/inlayHint` handler: Neovim's own, given the hints in their new places.
---@type lsp.Handler
function M.handler(err, result, ctx, config)
  local client = vim.lsp.get_client_by_id(ctx.client_id)
  if not err and result and client and ctx.bufnr and vim.api.nvim_buf_is_loaded(ctx.bufnr) then
    result = M.place(result, ctx.bufnr, client.offset_encoding)
  end
  return vim.lsp.handlers["textDocument/inlayHint"](err, result, ctx, config)
end

return M
