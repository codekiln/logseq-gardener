-- Shared by defaults.lua and options.lua: write a DONE block at the end of the buffer, wait for
-- lsg lsp to mark its first line `deprecated`, and return whether that line is struck through.
-- The block is removed again before returning.
return function(buf, fail)
  local last = vim.api.nvim_buf_line_count(buf)
  vim.api.nvim_buf_set_lines(buf, last, last, false, { "- DONE Weigh the flour" })
  local marked = vim.wait(20000, function()
    for _, token in ipairs(vim.lsp.semantic_tokens.get_at_pos(buf, last, 7) or {}) do
      if token.modifiers.deprecated then
        return true
      end
    end
    return false
  end, 50)
  vim.api.nvim_buf_set_lines(buf, last, last + 1, false, {})
  vim.bo[buf].modified = false
  if not marked then
    fail("the DONE block's first line has no deprecated token: " .. vim.inspect(vim.lsp.semantic_tokens.get_at_pos(buf, last, 7)))
  end
  -- Neovim draws a token's `deprecated` modifier with `@lsp.mod.deprecated.<filetype>`.
  local group = "@lsp.mod.deprecated." .. vim.bo[buf].filetype
  return vim.fn.synIDattr(vim.fn.synIDtrans(vim.fn.hlID(group)), "strikethrough") == "1"
end
